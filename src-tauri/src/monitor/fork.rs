//! The fork's own parts of monitor.rs, kept here (#215) so a sync with the
//! original project doesn't conflict on them: one login at a time through a
//! jump host (`jump_turn`), and the handler methods that refuse every channel
//! a server tries to open (`refuse_server_channels!`). monitor.rs brings it in
//! with `use fork::*`.
//!
//! The original project monitors through a server's jump host itself now
//! (their #494), with the same host-key check as a terminal
//! (`ssh_manager::check_host_key`, where the fork's stricter rules are hooked
//! in: trust_policy.rs), so the fork's own way through it is gone.

use super::*;

/// A turn in the jump host's login queue (multiexec.rs), the same one the
/// terminals and any ProxyJump chain through it wait in, so a jump host
/// isn't sent more logins at once than its MaxStartups lets in. Its queue is
/// its address (hop_policy::queue_key). Held for the whole connect, and let
/// go before the wait for a retry (run_poller).
pub(super) async fn jump_turn(app: &AppHandle, jump: Option<&Target>) -> Option<tokio::sync::OwnedSemaphorePermit> {
    let key = crate::hop_policy::queue_key(&jump?.auth.host, jump?.auth.port);
    crate::multiexec::login_turn_until_dropped(app, &key).await
}

/// MonitorHandler's methods that refuse every channel the server tries to
/// open, for use inside its `impl client::Handler`: a monitor connection only
/// opens its own exec channels, as ClientHandler does (ssh_manager.rs), and
/// russh's defaults accept them.
macro_rules! refuse_server_channels {
    () => {
            // A monitor connection only opens its own exec channels, so every
            // channel the server tries to open is refused, as ClientHandler does
            // (ssh_manager.rs). russh's defaults accept them.
            async fn server_channel_open_session(
                &mut self,
                _channel: russh::Channel<client::Msg>,
                reply: client::ChannelOpenHandle,
                _session: &mut client::Session,
            ) -> Result<(), Self::Error> {
                reply.reject(russh::ChannelOpenFailure::AdministrativelyProhibited).await;
                Ok(())
            }

            async fn server_channel_open_direct_tcpip(
                &mut self,
                _channel: russh::Channel<client::Msg>,
                _host_to_connect: &str,
                _port_to_connect: u32,
                _originator_address: &str,
                _originator_port: u32,
                reply: client::ChannelOpenHandle,
                _session: &mut client::Session,
            ) -> Result<(), Self::Error> {
                reply.reject(russh::ChannelOpenFailure::AdministrativelyProhibited).await;
                Ok(())
            }

            async fn server_channel_open_forwarded_tcpip(
                &mut self,
                _channel: russh::Channel<client::Msg>,
                _connected_address: &str,
                _connected_port: u32,
                _originator_address: &str,
                _originator_port: u32,
                reply: client::ChannelOpenHandle,
                _session: &mut client::Session,
            ) -> Result<(), Self::Error> {
                reply.reject(russh::ChannelOpenFailure::AdministrativelyProhibited).await;
                Ok(())
            }

            async fn server_channel_open_direct_streamlocal(
                &mut self,
                _channel: russh::Channel<client::Msg>,
                _socket_path: &str,
                reply: client::ChannelOpenHandle,
                _session: &mut client::Session,
            ) -> Result<(), Self::Error> {
                reply.reject(russh::ChannelOpenFailure::AdministrativelyProhibited).await;
                Ok(())
            }

            async fn server_channel_open_forwarded_streamlocal(
                &mut self,
                _channel: russh::Channel<client::Msg>,
                _socket_path: &str,
                reply: client::ChannelOpenHandle,
                _session: &mut client::Session,
            ) -> Result<(), Self::Error> {
                reply.reject(russh::ChannelOpenFailure::AdministrativelyProhibited).await;
                Ok(())
            }

            async fn server_channel_open_agent_forward(
                &mut self,
                _channel: russh::Channel<client::Msg>,
                reply: client::ChannelOpenHandle,
                _session: &mut client::Session,
            ) -> Result<(), Self::Error> {
                reply.reject(russh::ChannelOpenFailure::AdministrativelyProhibited).await;
                Ok(())
            }

            async fn server_channel_open_x11(
                &mut self,
                _channel: russh::Channel<client::Msg>,
                _originator_address: &str,
                _originator_port: u32,
                reply: client::ChannelOpenHandle,
                _session: &mut client::Session,
            ) -> Result<(), Self::Error> {
                reply.reject(russh::ChannelOpenFailure::AdministrativelyProhibited).await;
                Ok(())
            }

            async fn server_channel_open_unknown(
                &mut self,
                _channel: russh::Channel<client::Msg>,
                reply: client::ChannelOpenHandle,
                _session: &mut client::Session,
            ) -> Result<(), Self::Error> {
                reply.reject(russh::ChannelOpenFailure::AdministrativelyProhibited).await;
                Ok(())
            }
    };
}
pub(crate) use refuse_server_channels;

// Monitoring through a jump host, under the fork's rules (#215).
#[cfg(test)]
mod jump_host_tests;

// The lines that bring this in, and use it, in monitor.rs (fork_hooks.rs).
#[cfg(test)]
mod hook_tests {
    #[test]
    fn the_hooks_are_in_place() {
        crate::fork_hooks::assert_hooks(
            "monitor.rs",
            include_str!("../monitor.rs"),
            &[
                ("", "mod fork;", 1),
                ("", "pub(crate) use fork::*;", 1),
                ("", "refuse_server_channels!();", 1),
                ("run_poller", "jump_turn(&app, jump.as_ref())", 1),
                ("run_poller", "drop(turn);", 1),
            ],
        );
        // Before the connect it guards.
        crate::fork_hooks::assert_in_order(
            "monitor.rs",
            include_str!("../monitor.rs"),
            "run_poller",
            &["jump_turn(&app, jump.as_ref())", "connect_for_monitor(&db, &target, jump.as_ref()", "drop(turn);", "match connected {"],
        );
    }
}
