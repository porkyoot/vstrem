//! Dedicated non-blocking `PipeWire` video producer thread (`MainLoop`, `Context`, `Core`, `Stream`).

use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;

use pipewire as pw;
use pw::{properties::properties, spa};
use spa::pod::Pod;

use crate::pipewire_pod::{PipeWireStreamParams, build_rgba_format_pod};

#[derive(Default)]
struct SharedFrameSlot {
    rgba: Vec<u8>,
    ready: bool,
}

pub struct PipeWireProducer {
    latest_frame: Arc<Mutex<SharedFrameSlot>>,
    quit_tx: pw::channel::Sender<()>,
    worker: Option<JoinHandle<()>>,
}

impl PipeWireProducer {
    pub fn spawn(params: PipeWireStreamParams) -> Result<Self, String> {
        let cap = usize::try_from(params.width)
            .unwrap_or(0)
            .saturating_mul(usize::try_from(params.height).unwrap_or(0))
            .saturating_mul(4);
        let latest_frame = Arc::new(Mutex::new(SharedFrameSlot {
            rgba: Vec::with_capacity(cap),
            ready: false,
        }));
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
            slot.rgba.clear();
            slot.rgba.extend_from_slice(rgba);
            slot.ready = true;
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
    latest_frame: &Arc<Mutex<SharedFrameSlot>>,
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
    latest_frame: &Arc<Mutex<SharedFrameSlot>>,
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
    latest: &Arc<Mutex<SharedFrameSlot>>,
    stride: i32,
) {
    let Some(mut buffer) = stream.dequeue_buffer() else {
        return;
    };
    let datas = buffer.datas_mut();
    let Some(data) = datas.first_mut() else {
        return;
    };
    let Ok(mut slot) = latest.try_lock() else {
        return;
    };
    if !slot.ready {
        return;
    }
    slot.ready = false;
    let frame = slot.rgba.as_slice();
    let copied = data.data().map_or(0, |slice| {
        let n = frame.len().min(slice.len());
        slice[..n].copy_from_slice(&frame[..n]);
        n
    });
    drop(slot);
    let chunk = data.chunk_mut();
    *chunk.offset_mut() = 0;
    *chunk.stride_mut() = stride;
    *chunk.size_mut() = u32::try_from(copied).unwrap_or(0);
}

#[cfg(test)]
mod tests {
    use super::SharedFrameSlot;

    #[test]
    fn shared_frame_slot_reuses_allocated_capacity_across_updates() {
        let mut slot = SharedFrameSlot {
            rgba: Vec::with_capacity(16),
            ready: false,
        };
        let ptr_before = slot.rgba.as_ptr();
        slot.rgba.clear();
        slot.rgba.extend_from_slice(&[1, 2, 3, 4]);
        slot.ready = true;
        assert!(slot.ready);
        assert_eq!(slot.rgba.as_ptr(), ptr_before);
    }
}
