use std::future::Future;

use tokio::sync::mpsc;

use super::*;

pub type MessageTx = mpsc::UnboundedSender<Message>;

impl App {
    pub fn request_leaves(&mut self, tx: &MessageTx) {
        if !self.leaves_job.start() {
            return;
        }

        self.set_request_status("Loading leaves...");
        spawn_request(tx, async { Message::Leaves(fetch_leaves().await) });
    }

    /// Details for whatever is selected: a search result while searching,
    /// otherwise the installed package.
    pub fn request_details(&mut self, load: DetailsLoad, tx: &MessageTx) {
        let Some(pkg) = self.selected_package_name().map(str::to_string) else {
            return;
        };

        self.request_details_for(&pkg, load, tx);
    }

    pub fn request_details_for(&mut self, pkg: &str, load: DetailsLoad, tx: &MessageTx) {
        self.request_details_inner(pkg, load, tx, false);
    }

    pub fn request_details_forced(&mut self, pkg: &str, load: DetailsLoad, tx: &MessageTx) {
        self.request_details_inner(pkg, load, tx, true);
    }

    fn request_details_inner(&mut self, pkg: &str, load: DetailsLoad, tx: &MessageTx, force: bool) {
        // Only a duplicate if what is in flight already covers this load: a
        // basic load running for the package must not swallow a request for
        // its deps/uses.
        let wants_full = matches!(load, DetailsLoad::Full);
        if self.pending_details.as_deref() == Some(pkg)
            && (self.pending_details_full || !wants_full)
        {
            return;
        }

        if !force && let Some(existing) = self.details_cache.get(pkg) {
            let has_everything = match load {
                DetailsLoad::Basic => true,
                DetailsLoad::Full => existing.deps.is_some() && existing.uses.is_some(),
            };
            if has_everything {
                return;
            }
        }

        let pkg = pkg.to_string();
        self.pending_details = Some(pkg.clone());
        self.pending_details_full = wants_full;
        // Details load on every selection change, so they update the status
        // line without forcing a redraw of their own.
        self.status = match load {
            DetailsLoad::Basic => "Loading details...",
            DetailsLoad::Full => "Loading deps/uses...",
        }
        .to_string();
        self.last_refresh = Instant::now();

        spawn_request(tx, async move {
            let result = match load {
                DetailsLoad::Basic => fetch_details_basic(&pkg).await,
                DetailsLoad::Full => fetch_details_full(&pkg).await,
            };
            Message::Details { pkg, load, result }
        });
    }

    pub fn request_sizes(&mut self, tx: &MessageTx) {
        if !self.sizes_job.start() {
            return;
        }

        self.set_request_status("Loading sizes...");
        spawn_request(tx, async { Message::Sizes(fetch_sizes().await) });
    }

    pub fn request_casks(&mut self, tx: &MessageTx) {
        if !self.casks_job.start() {
            return;
        }

        self.set_request_status("Loading casks...");
        spawn_request(tx, async { Message::Casks(fetch_casks().await) });
    }

    pub fn request_graph(&mut self, tx: &MessageTx) {
        if !self.graph_job.start() {
            return;
        }

        spawn_request(tx, async { Message::Graph(fetch_dependency_graph().await) });
    }

    pub fn request_status(&mut self, tx: &MessageTx) {
        if !self.status_job.start() {
            return;
        }

        self.set_request_status("Checking status...");
        let known_leaves = (!self.leaf_formulae.is_empty()).then(|| self.leaf_formulae.clone());
        spawn_request(tx, async move {
            Message::Status(fetch_status(known_leaves).await)
        });
    }

    /// Deliberately quiet: no status-line text and no spinner. The doctor run
    /// outlives the rest of the status check, and announcing it would put the
    /// panel back to looking busy for the second it saves.
    pub fn request_doctor(&mut self, tx: &MessageTx) {
        if !self.doctor_job.start() {
            return;
        }

        spawn_request(tx, async { Message::Doctor(fetch_doctor().await) });
    }

    /// Starts a command, or explains on the status line why it cannot: only
    /// one runs at a time. Returns whether it started, so callers only claim
    /// the status line for a command that is actually running.
    pub fn request_command(&mut self, kind: CommandKind, args: &[&str], tx: &MessageTx) -> bool {
        if self.command_job.is_running() {
            let running = self.last_command.map_or("a command", CommandKind::label);
            self.set_request_status(format!("Busy: wait for {running} to finish"));
            return false;
        }
        self.command_job.start();

        self.last_command = Some(kind);
        self.last_command_target = if kind.has_named_target() {
            args.last().map(|value| (*value).to_string())
        } else {
            None
        };
        self.last_command_args = args.iter().map(|arg| (*arg).to_string()).collect();
        self.last_command_output.clear();
        self.last_command_error = None;
        self.set_request_status(format!("Running {kind}..."));

        let args = self.last_command_args.clone();
        spawn_request(tx, async move {
            let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
            let result = run_command(kind.binary(), &arg_refs).await;
            Message::Command { kind, result }
        });
        true
    }

    fn set_request_status(&mut self, status: impl Into<String>) {
        self.set_status(status);
        self.needs_redraw = true;
    }
}

fn spawn_request<Fut>(tx: &MessageTx, task: Fut)
where
    Fut: Future<Output = Message> + Send + 'static,
{
    let tx = tx.clone();
    tokio::spawn(async move {
        let _ = tx.send(task.await);
    });
}

#[cfg(test)]
mod tests {
    use tokio::sync::mpsc;

    use super::*;

    /// A command pressed while another runs used to vanish: the request was
    /// dropped, and the caller then claimed the status line as if it ran.
    #[tokio::test]
    async fn a_second_command_is_refused_out_loud() {
        let (tx, _rx) = mpsc::unbounded_channel();
        let mut app = App::new();
        app.command_job.start();
        app.last_command = Some(CommandKind::Upgrade);

        assert!(!app.request_command(CommandKind::Install, &["install", "wget"], &tx));
        assert!(app.status.contains("upgrade"), "status: {}", app.status);
        assert_eq!(app.last_command, Some(CommandKind::Upgrade));
    }

    #[tokio::test]
    async fn deps_are_not_swallowed_by_a_basic_load_in_flight() {
        let (tx, _rx) = mpsc::unbounded_channel();
        let mut app = App::new();
        app.pending_details = Some("wget".to_string());
        app.pending_details_full = false;

        app.request_details_for("wget", DetailsLoad::Full, &tx);
        assert!(app.pending_details_full, "the deps/uses load should start");

        // The basic load lands first; the deps/uses one is still awaited.
        app.apply_message(Message::Details {
            pkg: "wget".to_string(),
            load: DetailsLoad::Basic,
            result: Err(anyhow::anyhow!("ignored")),
        });
        assert_eq!(app.pending_details.as_deref(), Some("wget"));

        app.apply_message(Message::Details {
            pkg: "wget".to_string(),
            load: DetailsLoad::Full,
            result: Err(anyhow::anyhow!("ignored")),
        });
        assert!(app.pending_details.is_none());
    }

    #[test]
    fn a_stale_details_answer_leaves_the_pending_request_alone() {
        let mut app = App::new();
        app.pending_details = Some("curl".to_string());

        app.apply_message(Message::Details {
            pkg: "wget".to_string(),
            load: DetailsLoad::Basic,
            result: Err(anyhow::anyhow!("ignored")),
        });
        assert_eq!(app.pending_details.as_deref(), Some("curl"));
    }
}
