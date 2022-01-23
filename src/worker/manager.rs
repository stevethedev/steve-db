use std::sync::mpsc::{channel, Receiver, Sender};

#[derive(Clone)]
pub struct WorkerSender<TRequest: Clone, TResponse: Clone> {
    sender: Sender<(Sender<TResponse>, TRequest)>,
}

impl<TRequest: Clone, TResponse: Clone> WorkerSender<TRequest, TResponse> {
    pub fn send(&self, request: TRequest) -> Receiver<TResponse> {
        let (tx, rx) = channel();
        if let Err(err) = self.sender.send((tx, request)) {
            eprint!("Send Error: {:?}", err);
        }
        rx
    }
}

/// This function accepts a worker function that provides a bottle-neck to a
/// managed resource. Only one instance of the worker is started, and client
/// code interacts with it by providing a short-lived response-channel and a
/// function parameter.
///
/// ## Parameters
///
/// - `worker` is the managed worker to start.
///
/// ## Returns
///
/// - A tuple where the first value is the `join` function and the second
///   value is a `Sender`. That `Sender` accepts a tuple where the first
///   value is a `Sender` that will be used to transmit the value to a
///   corresponding `Receiver`, while the second is the value to pass into
///   the worker function.
pub fn manage_worker<TRequest: Clone, TResponse: Clone>(
    worker: impl 'static + Send + Fn(TRequest) -> TResponse,
) -> (
    impl FnOnce() -> std::thread::Result<()>,
    WorkerSender<TRequest, TResponse>,
)
where
    TRequest: 'static + Send + Sync,
    TResponse: 'static + Send + Sync,
{
    let (sender, receiver) = channel::<(Sender<TResponse>, TRequest)>();
    let (stop_sender, stop_receiver) = channel::<()>();

    let handle = std::thread::spawn(move || loop {
        if stop_receiver.try_recv().is_ok() {
            break;
        }

        if let Ok((responder, request)) = receiver.try_recv() {
            let response = worker(request);
            if let Err(err) = responder.send(response) {
                eprintln!("Error sending response from worker: {:?}", err);
            }
        }
    });

    let terminator = move || {
        if let Err(err) = stop_sender.send(()) {
            eprintln!("Error stopping worker: {:?}", err);
        }
        handle.join()
    };

    (terminator, WorkerSender { sender })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workers() {
        let (join, request) = manage_worker(|request| request);
        let result = request.send(5).recv();
        assert_eq!(result, Ok(5));
        join().unwrap();
    }
}
