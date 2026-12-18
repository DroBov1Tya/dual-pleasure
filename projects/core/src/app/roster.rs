//! The list of connected controllers clients see, kept current.

use std::sync::Arc;
use std::time::Duration;

use dp_protocol::controller::ControllerInfo;

use super::Shared;

const EVERY: Duration = Duration::from_millis(100);

pub fn spawn(shared: Arc<Shared>) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(EVERY);
        loop {
            tick.tick().await;
            let list = build(&shared);
            shared.controllers.send_if_modified(|current| {
                if *current == list {
                    false
                } else {
                    *current = list;
                    true
                }
            });
        }
    });
}

fn build(shared: &Shared) -> Vec<ControllerInfo> {
    let mut sessions = shared.sessions.lock().expect("sessions");
    sessions.retain(|s| !s.is_finished());
    let hidden = shared.hidden.lock().expect("hidden");
    let problems = shared.hiding_problems.lock().expect("hiding problems");
    let mut list: Vec<ControllerInfo> = sessions
        .iter()
        .map(|s| {
            let mut info = s.info.borrow().clone();
            info.hidden =
                hidden.get(&info.id).is_some_and(|path| *path == crate::device::instance_id_from_path(&s.path));
            info.hiding_problem = problems.get(&info.id).cloned();
            info
        })
        .collect();
    drop(sessions);
    list.extend(super::xbox::infos(shared));
    list
}
