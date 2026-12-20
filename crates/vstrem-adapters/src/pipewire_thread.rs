//! Dedicated non-blocking `PipeWire` video producer thread (`MainLoop`, `Context`, `Core`, `Stream`).

use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;

use pipewire as pw;
use pw::{properties::properties, spa};
use spa::param::video::VideoFormat;
use spa::pod::{Pod, Property, Value};

/// Parameters required by the background `PipeWire` video producer thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipeWireStreamParams {
    pub node_name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

pub struct PipeWireProducer {
    latest_frame: Arc<Mutex<Option<Vec<u8>>>>,
    quit_tx: pw::channel::Sender<()>,
    worker: Option<JoinHandle<()>>,
}

impl PipeWireProducer {
    pub fn spawn(params: PipeWireStreamParams) -> Result<Self, String> {
        let latest_frame = Arc::new(Mutex::new(None));
        let (quit_tx, quit_rx) = pw::channel::channel::<()>();
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), String>>(1);

        let frame_slot = Arc::clone(&latest_frame);
        let worker = std::thread::spawn(move || {
            run_pipewire_loop(&params, &frame_slot, quit_rx, &ready_tx);
        });

        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                latest_frame,
                quit_tx,
                worker: Some(worker),
            }),
            Ok(Err(err)) => {
                join_worker(worker);
                Err(err)
            }
            Err(err) => {
                join_worker(worker);
                Err(format!("pipewire startup channel closed: {err}"))
            }
        }
    }

    pub fn push_latest_frame(&self, rgba: &[u8]) {
        if let Ok(mut slot) = self.latest_frame.try_lock() {
            *slot = Some(rgba.to_vec());
        }
    }
}

impl Drop for PipeWireProducer {
    fn drop(&mut self) {
        if self.quit_tx.send(()).is_err() {
            tracing::trace!("pipewire_quit_channel_already_closed");
        }
        if let Some(handle) = self.worker.take() {
            join_worker(handle);
        }
    }
}

fn join_worker(handle: JoinHandle<()>) {
    if handle.join().is_err() {
        tracing::debug!("pipewire_producer_thread_panicked");
    }
}

fn send_ready(ready_tx: &mpsc::SyncSender<Result<(), String>>, result: Result<(), String>) {
    if let Err(err) = ready_tx.send(result) {
        tracing::debug!(error = %err, "pipewire_ready_channel_closed");
    }
}

fn run_pipewire_loop(
    params: &PipeWireStreamParams,
    latest_frame: &Arc<Mutex<Option<Vec<u8>>>>,
    quit_rx: pw::channel::Receiver<()>,
    ready_tx: &mpsc::SyncSender<Result<(), String>>,
) {
    pw::init();
    let Ok(mainloop) = pw::main_loop::MainLoopRc::new(None) else {
        send_ready(ready_tx, Err("pipewire mainloop init failed".to_owned()));
        return;
    };
    let loop_for_quit = mainloop.clone();
    let _quit_watch = quit_rx.attach(mainloop.loop_(), move |()| {
        loop_for_quit.quit();
    });

    if let Err(err) = connect_and_run_stream(&mainloop, params, latest_frame, ready_tx) {
        send_ready(ready_tx, Err(err));
    }
}

fn connect_and_run_stream(
    mainloop: &pw::main_loop::MainLoopRc,
    params: &PipeWireStreamParams,
    latest_frame: &Arc<Mutex<Option<Vec<u8>>>>,
    ready_tx: &mpsc::SyncSender<Result<(), String>>,
) -> Result<(), String> {
    let context = pw::context::ContextRc::new(mainloop, None)
        .map_err(|e| format!("pipewire context init failed: {e}"))?;
    let core = context
        .connect_rc(None)
        .map_err(|e| format!("pipewire daemon connect failed: {e}"))?;
    let stream = create_video_stream(&core, params)
        .map_err(|e| format!("pipewire stream create failed: {e}"))?;

    let stride = i32::try_from(params.width.saturating_mul(4)).unwrap_or(i32::MAX);
    let slot = Arc::clone(latest_frame);
    let _listener = stream
        .add_local_listener_with_user_data(slot)
        .process(move |stream, latest| {
            write_next_buffer(stream, latest, stride);
        })
        .register()
        .map_err(|e| format!("pipewire listener register failed: {e}"))?;

    let pod_bytes = build_rgba_format_pod(params)?;
    let pod =
        Pod::from_bytes(&pod_bytes).ok_or_else(|| "pipewire format pod invalid".to_owned())?;
    let mut pod_params = [pod];
    let flags = pw::stream::StreamFlags::AUTOCONNECT
        | pw::stream::StreamFlags::MAP_BUFFERS
        | pw::stream::StreamFlags::RT_PROCESS;
    stream
        .connect(spa::utils::Direction::Output, None, flags, &mut pod_params)
        .map_err(|e| format!("pipewire stream connect: {e}"))?;

    send_ready(ready_tx, Ok(()));
    mainloop.run();
    Ok(())
}

fn create_video_stream<'c>(
    core: &'c pw::core::CoreRc,
    params: &PipeWireStreamParams,
) -> Result<pw::stream::StreamBox<'c>, pw::Error> {
    pw::stream::StreamBox::new(
        core,
        &params.node_name,
        properties! {
            *pw::keys::MEDIA_TYPE => "Video",
            *pw::keys::MEDIA_CATEGORY => "Source",
            *pw::keys::MEDIA_ROLE => "Camera",
        },
    )
}

fn write_next_buffer(
    stream: &pw::stream::Stream,
    latest: &Arc<Mutex<Option<Vec<u8>>>>,
    stride: i32,
) {
    let Some(mut buffer) = stream.dequeue_buffer() else {
        return;
    };
    let datas = buffer.datas_mut();
    let Some(data) = datas.first_mut() else {
        return;
    };
    let Some(frame) = latest.try_lock().ok().and_then(|mut s| s.take()) else {
        return;
    };
    let copied = data.data().map_or(0, |slice| {
        let n = frame.len().min(slice.len());
        slice[..n].copy_from_slice(&frame[..n]);
        n
    });
    let chunk = data.chunk_mut();
    *chunk.offset_mut() = 0;
    *chunk.stride_mut() = stride;
    *chunk.size_mut() = u32::try_from(copied).unwrap_or(0);
}

fn build_rgba_format_pod(params: &PipeWireStreamParams) -> Result<Vec<u8>, String> {
    let properties = vec![
        Property::new(
            spa::sys::SPA_FORMAT_mediaType,
            Value::Id(spa::utils::Id(spa::sys::SPA_MEDIA_TYPE_video)),
        ),
        Property::new(
            spa::sys::SPA_FORMAT_mediaSubtype,
            Value::Id(spa::utils::Id(spa::sys::SPA_MEDIA_SUBTYPE_raw)),
        ),
        Property::new(
            spa::sys::SPA_FORMAT_VIDEO_format,
            Value::Id(spa::utils::Id(VideoFormat::RGBA.as_raw())),
        ),
        Property::new(
            spa::sys::SPA_FORMAT_VIDEO_size,
            Value::Rectangle(spa::utils::Rectangle {
                width: params.width.max(1),
                height: params.height.max(1),
            }),
        ),
        Property::new(
            spa::sys::SPA_FORMAT_VIDEO_framerate,
            Value::Fraction(spa::utils::Fraction {
                num: params.fps.max(1),
                denom: 1,
            }),
        ),
    ];
    let obj = Value::Object(spa::pod::Object {
        type_: spa::sys::SPA_TYPE_OBJECT_Format,
        id: spa::sys::SPA_PARAM_EnumFormat,
        properties,
    });
    let (cursor, _) =
        spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &obj)
            .map_err(|_| "pod serialize failed".to_owned())?;
    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use super::{PipeWireStreamParams, build_rgba_format_pod};

    #[test]
    fn serializes_valid_spa_rgba_video_format_pod() -> Result<(), String> {
        let pod = build_rgba_format_pod(&PipeWireStreamParams {
            node_name: "vstrem-test".to_owned(),
            width: 640,
            height: 480,
            fps: 60,
        })?;
        assert_ne!(pod, Vec::<u8>::new());
        Ok(())
    }
}
