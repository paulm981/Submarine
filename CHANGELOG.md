# Changelog

This changelog lists the releases of [paulm981/Submarine](https://github.com/paulm981/Submarine), newest first.

- Each release is one merge to main, numbered with the original project's version and the fork's count, such as `v0.4.0-fork.2`. The title bar shows it.
- Before `v0.3.8-fork.1`, merges were numbered builds instead, down to build 236 and the summary below it.
- Sections called **From the original project** list what came in from [SinaXhpm/Submarine](https://github.com/SinaXhpm/submarine), with that project's pull request numbers.
- [FORK.md](FORK.md) explains what the fork does differently, and which of the original project's changes it hasn't taken yet.

## Next release

## v0.6.0-fork.8

- **Logins that ask for a password and a code no longer drop right away.** On a server that wants both (OpenSSH with PAM, such as Google Authenticator), the password now goes through the server's own questions first, as OpenSSH's client does, so the tab no longer says "Connection lost" just after a right code. Jump hosts too. (Their [#519](https://github.com/SinaXhpm/submarine/pull/519); [#389](https://github.com/paulm981/Submarine/issues/389))

## v0.6.0-fork.7

- **Use Submarine as the SSH bridge for AI apps you start yourself.** Claude Desktop, the Codex app, Antigravity, T3 Code and other apps can now connect the way Claude Code from Home's menu does, and never get a key or a password. **Settings › AI tools** gives the line to add to each app. When one connects, the AI panel asks you to allow it, and then you share servers with it as usual. ([#387](https://github.com/paulm981/Submarine/issues/387))

## v0.6.0-fork.6

- **Cleaner, easier-to-scan Settings with cross-tab search.** Settings now has a search box beside the category tabs that filters across all tabs, folds long upstream setting descriptions to two lines (click **… more** to expand in place), balances the Terminal tab across both columns, moves SSH **Authentication** (`ssh-agent` and `~/.ssh/config`) to **Servers & sessions**, and tightens the fork's own settings copy with details tucked under **Learn more**. ([#385](https://github.com/paulm981/Submarine/issues/385))

## v0.6.0-fork.5

- **Share many tabs with AI from the tab itself.** The **▾** beside a server tab's Share with AI opens a list of the open servers, with All and None, so sharing or unsharing thirty tabs takes one click. ([#383](https://github.com/paulm981/Submarine/issues/383))
- **Share new tabs as they open.** Tick **Also share tabs I open from now on** under any AI tab's Servers list, and each SSH tab you open after that is shared with that AI tab once it connects. Each command still waits for your Allow. It's off until you tick it, and ends when you untick it or the AI tab closes. ([#383](https://github.com/paulm981/Submarine/issues/383))

## v0.6.0-fork.4

- **A tab or a terminal in a window of its own.** Drag a server tab, or one of its terminals, out of the tab strip, or pick **Open in new window** (Ctrl+Shift+N). It goes on where it was, with what scrolled by while it moved. **Back to the main window**, or a drag onto the main window, puts it back in its place. Server tabs now reorder as you drag them, the original project's way. ([#344](https://github.com/paulm981/Submarine/issues/344))
- **Import from Termius.** The import dialog's new **From Termius** tab reads the hosts from the Termius app on this computer (Windows, macOS, Linux): address, port, login, password, SSH key, group (as a folder), SOCKS5 or HTTP proxy and port forwards (saved stopped), and its snippets go to the Library if you leave the box ticked. A Termius CSV can be pasted too. In a shared profile you're asked before keys and passwords go in. ([#351](https://github.com/paulm981/Submarine/issues/351))
- **Termius's trusted host keys come too.** A server imported from Termius that has no host key on file here gets the ones Termius trusts, so its first connection doesn't ask again. A key already trusted here is never replaced, so a changed key is still warned about. ([#351](https://github.com/paulm981/Submarine/issues/351))
- **A mirror over FTP keeps a replaced file's permissions on a server that allows one connection.** Before, a private file's new copy could come out readable by everyone there. Now the permissions are set once the upload is done, and where the server can't set them, a copy that would be more open than the file it replaces isn't put in its place: the mirror says so, and the old file stays. ([#367](https://github.com/paulm981/Submarine/issues/367))
- **Closing a tab stops its jump host login at once.** A jump host that was slow to accept a key or a password kept the login going for up to five minutes after its tab was closed, holding a login slot on the jump host. Now each step ends when the tab closes, or when the jump host stays quiet too long. ([#370](https://github.com/paulm981/Submarine/issues/370))
- **A passcode after Submarine was minimized or not used for long, from the original project.** Off by default: turn it on in the Profile page, with a time of its own for each, from 1 minute to 7 days. Your sessions stay connected behind the lock screen, and the profile's password works too. ([#376](https://github.com/paulm981/Submarine/issues/376))
- **Arch Linux: the package is now named `submarine-ssh`.** The download keeps its file name. When you install it, pacman asks once to remove `submarine`: answer yes. ([#376](https://github.com/paulm981/Submarine/issues/376))

## v0.6.0-fork.3

- **Remote Desktop through an RD Gateway, and more from the original project.** An RDP server can be reached through a Microsoft RD Gateway: set its address and login in the server's RDP settings. In a shared profile, a teammate's change to a gateway waits for your OK. The RDP app can use all monitors, show its connection bar and pick its colours. A second paste in a row works in the built-in RDP client. A double-click on a form's X no longer clicks what was behind it. Small fixes in FTP, the session log and server info. ([#365](https://github.com/paulm981/Submarine/issues/365))
- **A colour and an icon for folders and servers, and safer mirrors.** Folders and servers in the server list can have a colour and an icon. SFTP scripts and mirrors no longer lose a file, and say what they leave out. On Linux, an edited remote file uploads while the editor is still open, and Flatpak and Wayland work better. A mirror no longer gives a file "no permissions at all" when the server doesn't say what they were. From the original project. ([#365](https://github.com/paulm981/Submarine/issues/365))
- **Logins that need a key and then a password, and safer sharing.** A server that asks for a key and then a password can be logged in to, and a key the ssh-agent won't sign with no longer ends the login. In a shared profile, a server someone moved isn't connected to by anything until you allow it, "Save password" starts off and says why, a quick connect is saved without its password, and a login, key or jump host that comes back is used again by its servers. An edit on a computer whose clock is behind is no longer undone. From the original project. ([#365](https://github.com/paulm981/Submarine/issues/365))
- **Monitoring trusts the host keys a terminal trusts.** A server whose key is in your `~/.ssh/known_hosts`, or signed by a CA listed there, is monitored without opening a terminal to it first. A running monitor follows the server as it's saved: an edited address, login, key or jump host counts at once, and a server that can't be monitored any more says why. The app's own trusted keys still come first: if known_hosts lists a key other than the one the app trusts, monitoring doesn't log in. From the original project. ([#365](https://github.com/paulm981/Submarine/issues/365))
- **A jump host goes through its own proxy.** A jump host saved with a SOCKS5 or HTTP proxy is reached through that proxy, for terminals, files, FTP, Remote Desktop, VNC, telnet and monitoring. Before, its proxy was ignored. A server's own proxy isn't used when it has a jump host, and the log now says so. From the original project. ([#365](https://github.com/paulm981/Submarine/issues/365))
- **Smaller connection fixes.** An IPv6 address in brackets works everywhere. A VNC or Remote Desktop tab through a jump host isn't cut after 15 quiet minutes. A jump host that refuses the login no longer offers "Try another password", which would have gone to the server behind it. Deleting a server names the servers that go through it, and the server form shows a deleted jump host as "(deleted server)". From the original project. ([#365](https://github.com/paulm981/Submarine/issues/365))
- **A jump host's proxy must be complete.** A jump host saved with a proxy but no proxy address now stops with "The SOCKS5 proxy has no host" (or HTTP), for every server that goes through it. Before, the proxy was ignored. From the original project. ([#365](https://github.com/paulm981/Submarine/issues/365))
- **The session tree shows a folder's or server's own icon and colour,** as the Servers page does. A folder or server without one looks as before. ([#373](https://github.com/paulm981/Submarine/issues/373))

## v0.6.0-fork.2

- **Share a set of servers with the AI in one step.** Right-click a folder in the session tree, or servers you selected, and pick Share with Claude Code (or Codex): the ones not open yet open, and each is shared as soon as it connects. Stop sharing takes them all off. In the AI pane, the Servers button lists the open servers with a tick each, and All and None. Each command still waits for your Allow, as before. ([#356](https://github.com/paulm981/Submarine/issues/356))
- **Remote Desktop fixes from the original project.** A held Shift no longer turns on Sticky Keys, Ctrl+Alt+End sends Ctrl+Alt+Del, the mouse pointer takes the server's shapes (resize arrows, the I-beam), Num Lock and Caps Lock stay in step, and the notes over the desktop no longer make it resize. ([#357](https://github.com/paulm981/Submarine/issues/357))
- **Monitoring: servers behind a jump host can be added again.** The Monitor page's Add list had stopped showing them; monitoring them through the jump host works as before. ([#357](https://github.com/paulm981/Submarine/issues/357))
- **Terminal: input methods on a Mac, and Nerd Font icons.** Typing Chinese or Japanese through a Mac input method no longer drops the next word after Shift or Caps Lock. Nerd Font icons (in a prompt, or tools like Zellij) draw when a Nerd Font is installed, and a glyph wider than its cell is scaled to fit. From the original project. ([#357](https://github.com/paulm981/Submarine/issues/357))
- **Serial ports: a port name per computer, local echo and the Enter key.** A serial server can have its own port name on each computer (COM3 on one, /dev/ttyUSB0 on another), local echo for a device that doesn't send back what you type, and a choice of what Enter sends. Android phones and tablets can open a serial port through a USB adapter. From the original project. ([#357](https://github.com/paulm981/Submarine/issues/357))
- **The AI chat: pick a model from a list, and answer its questions.** The chat's options list the provider's own models. The assistant can stop and ask you a question, with choices to press or a box to type in. A right-click on a chat opens its menu (rename, duplicate, continue in a new chat), a chat keeps answering while you work elsewhere, and Full access is confirmed by pressing twice instead of waiting 5 seconds. From the original project. ([#357](https://github.com/paulm981/Submarine/issues/357))
- **Share with AI from the title bar, like Broadcast.** The AI panel (the title bar's AI button) has a Servers button on each AI tab: it lists your open servers with a tick each, and All and None. Tick to share, untick to stop. ([#363](https://github.com/paulm981/Submarine/issues/363))

## v0.6.0-fork.1

- **A network card per server.** In a server's settings, pick which network card (Wi-Fi, Ethernet, a VPN) its connections leave by, on this computer. A jump host's connection follows it too. (Their [#440](https://github.com/SinaXhpm/submarine/pull/440); [#349](https://github.com/paulm981/Submarine/issues/349))
- **The AI assistant's chats, from the original project.** One chat can work on several servers; a chat can have a workspace folder on this computer; a Stop button in the message box while it answers; and text in a chat you can select and copy. Turning on Full access now asks with an "I'm sure" button that waits 5 seconds. (Their [#445](https://github.com/SinaXhpm/submarine/pull/445), [#448](https://github.com/SinaXhpm/submarine/pull/448), [#449](https://github.com/SinaXhpm/submarine/pull/449), [#450](https://github.com/SinaXhpm/submarine/pull/450); [#349](https://github.com/paulm981/Submarine/issues/349))
- **Copy from the server with OSC 52.** tmux, Vim and Neovim on a server can copy to this computer's clipboard, once you allow it in Settings › Terminal ("Let programs on the server copy to the clipboard"; off until you turn it on). (Their [#441](https://github.com/SinaXhpm/submarine/pull/441); [#349](https://github.com/paulm981/Submarine/issues/349))
- **More from the original project.** A middle click (or a key you set in Settings › Keyboard shortcuts) closes a tab, and copies a file's path in a file list. Messages to the AI assistant can be queued while it answers. A self-hosted sync server's own certificate can be pinned. Old-style (X10) mouse clicks reach programs on the server, and the Linux AppImage no longer crashes at start when bubblewrap is installed. (Their [#438](https://github.com/SinaXhpm/submarine/pull/438), [#455](https://github.com/SinaXhpm/submarine/pull/455), [#454](https://github.com/SinaXhpm/submarine/pull/454), [#439](https://github.com/SinaXhpm/submarine/pull/439), [#452](https://github.com/SinaXhpm/submarine/pull/452); [#349](https://github.com/paulm981/Submarine/issues/349))
- **Serial consoles.** A USB serial adapter, or a console cable to a switch or router, opens in a terminal tab. Add a server, pick "Serial port (this computer)", and choose the port, speed, parity and flow control. The tab has a Send break button. Works on Windows, macOS and Linux. (Their [#453](https://github.com/SinaXhpm/submarine/pull/453); [#349](https://github.com/paulm981/Submarine/issues/349))
- **Pin servers in the Recent row.** A pinned server stays at the front of the Recent row on the Servers page, even with "Keep recent servers" turned off in Settings. (Their [#460](https://github.com/SinaXhpm/submarine/pull/460); [#349](https://github.com/paulm981/Submarine/issues/349))
- **Start folders for a server's files.** A server's settings can say which folder its files open in, on the server and on this computer. The first time a tab shows its files, each side opens there. File columns can be dragged wider or narrower. (Their [#466](https://github.com/SinaXhpm/submarine/pull/466); [#349](https://github.com/paulm981/Submarine/issues/349))
- **Folders in the Library.** A command's tags are its folders, and `Web/Nginx` is a folder inside another. Drag a command onto a folder, or rename or remove a folder. Commands can be imported and exported as CSV or JSON. A secret command from an imported file must be shown once before it runs. (Their [#465](https://github.com/SinaXhpm/submarine/pull/465); [#349](https://github.com/paulm981/Submarine/issues/349))
- **The Profile panel's "to receive" count** no longer stays when nothing is left to sync. (Their [#464](https://github.com/SinaXhpm/submarine/pull/464); [#349](https://github.com/paulm981/Submarine/issues/349))
- Based on the original project's version 0.6.0, so releases are numbered `v0.6.0-fork.N` from now on. (Their [#461](https://github.com/SinaXhpm/submarine/pull/461); [#349](https://github.com/paulm981/Submarine/issues/349))

## v0.5.2-fork.7

- **Fixes from the original project.** Ctrl+V in an RDP or VNC tab pastes what you copied on the server. AI agents reach the app in more setups. Mirrors leave alone names that differ only in letter case. Confirm boxes do what the focused button says when you press Enter. Plus three rounds of smaller fixes: FTP, monitoring numbers and outages, firewall chains that open by themselves, Docker live logs, file dialogs that no longer close while you select text, two session logs of one file getting their own names, and more. Monitoring still watches servers behind a jump host, through it. (Their [#425](https://github.com/SinaXhpm/submarine/pull/425), [#426](https://github.com/SinaXhpm/submarine/pull/426), [#427](https://github.com/SinaXhpm/submarine/pull/427), [#420](https://github.com/SinaXhpm/submarine/pull/420), [#421](https://github.com/SinaXhpm/submarine/pull/421), [#423](https://github.com/SinaXhpm/submarine/pull/423), [#428](https://github.com/SinaXhpm/submarine/pull/428); [#342](https://github.com/paulm981/Submarine/issues/342))
- **A row of the servers you connected to last.** The Servers page shows the last 10 servers you connected to, at the bottom, one click away. Turn it off in Settings › Servers & sessions (**Show recent servers**). The list is kept on this computer only. (Their [#429](https://github.com/SinaXhpm/submarine/pull/429); [#342](https://github.com/paulm981/Submarine/issues/342))
- **SFTP scripts.** Keep psftp-style scripts in the Library's new **Scripts** tab and run them on a server: file commands one line at a time (put, get, rename, delete and the like). Run one from an SSH tab's Library panel, or an FTP tab's Scripts panel. In a shared profile, a script changed elsewhere waits for your review before it runs. (Their [#431](https://github.com/SinaXhpm/submarine/pull/431); [#342](https://github.com/paulm981/Submarine/issues/342))
- **Antigravity (`agy`) in AI tools and an option to hide the API assistant.** Antigravity CLI (`agy`) now appears alongside Claude Code and Codex in Home's AI tools menu (pre-configured via `ai-workspace/.agents/mcp_config.json`) and in **Settings › AI tools › AI agents** setup snippets. A new **Hide built-in API assistant** toggle in **Settings › AI tools** hides the built-in API-key assistant UI (the AI sidebar button, each server's AI tool tab, and AI Assistant settings) when using only local AI tools. ([#347](https://github.com/paulm981/Submarine/issues/347))

## v0.5.2-fork.6

- **Each computer keeps its own sessions.** A new terminal used to pick up any kept session waiting on that server, including one another computer, or another person on the same login, left behind after a dropped connection: you could land in someone else's shell. Now each computer only picks up its own. Another computer's sessions are in **Sessions…**, marked "another computer", for you to open on purpose. Sessions started before this update are listed there too. ([#338](https://github.com/paulm981/Submarine/issues/338))
- **Typing works right after scrolling back in a kept terminal.** Scrolled back with the mouse wheel, tmux used to swallow what you typed until you scrolled to the bottom. Now your keys go to the shell, and tmux leaves its scroll-back first. Scrolling also keeps working after a connection hiccup. ([#340](https://github.com/paulm981/Submarine/issues/340))
- **See which session a kept terminal is.** Hover over the small mark on its tab, or right-click the tab: it says which session it is, that a dropped connection keeps it running, and that closing ends it. The right-click menu also opens the server's sessions. Sessions from before the last update are labeled "from an earlier version". ([#340](https://github.com/paulm981/Submarine/issues/340))

## v0.5.2-fork.5

- **Closing a tab ends its kept sessions.** Terminals kept between connections used to keep running on the server after you closed their tab. Now closing the tab, or one of its terminals, ends its tmux or screen session, and what was running in it. Only a dropped connection (or Disconnect, or locking the profile) leaves them running, and connecting again takes you back to them. ([#336](https://github.com/paulm981/Submarine/issues/336))

## v0.5.2-fork.4

- **The mouse wheel scrolls back in terminals kept between connections.** Those terminals run in tmux on the server, and the wheel used to step through the shell's command history instead of scrolling. Now it scrolls tmux's history, and scrolling back to the bottom returns you to the prompt. Selecting text with the mouse works as before. In a full-screen program (less, vim), the wheel still sends ↑ and ↓ to it. ([#334](https://github.com/paulm981/Submarine/issues/334))

## v0.5.2-fork.3

- **Shorter server tabs when they're shared with an AI tab.** A tab where the AI may run commands without asking now shows only the amber AI icon, not words such as "read-only commands run". Hover over it to see what the AI may run there, or click it to change that. ([#327](https://github.com/paulm981/Submarine/issues/327))
- **Share every open server with an AI tab in one click.** The AI pane has **Share all open (N)**: it shares every connected SSH tab that isn't shared with that AI tab yet. Each server keeps its own approval level, so nothing runs without asking that didn't before. ([#328](https://github.com/paulm981/Submarine/issues/328))
- **Root through the AI works where dzdo can't be asked about a command first.** On servers whose dzdo is built on old sudo code (Centrify), a command the AI ran as root failed with "you may not specify both the `-l' option and [command]", even with the right password. Submarine now tries dzdo's root shell (`dzdo su -`), then the command with dzdo itself, and shows dzdo's own answer. A wrong password is still tried only once, and sudo never gets it. SFTP's root mode works there too. ([#329](https://github.com/paulm981/Submarine/issues/329))
- **Broadcast's terminals stay as you left them.** Going from Broadcast to Home or another tab and back used to leave every terminal on it blank. Each one now comes back showing what it showed, and the last 1000 lines above it, colours included. ([#331](https://github.com/paulm981/Submarine/issues/331))

## v0.5.2-fork.2

- **Submarine opens again on Windows.** v0.5.2-fork.1 installed but closed as soon as it started: Open terminal here set up its connection for a second launch before the app was ready for it. ([#325](https://github.com/paulm981/Submarine/issues/325))

## v0.5.2-fork.1

- **Open terminal here:** Right-clicking empty space in SFTP opens a terminal in that folder too; in SFTP root mode, server folders open as a root shell (`sudo` / `dzdo`); and the Windows setup adds **Open in Submarine** to Windows Explorer's folder right-click menus, handing folders off to a running window ([#72](https://github.com/paulm981/Submarine/issues/72))
- **The profile screen comes up at once, and sits quieter.** The black "Loading…" frame before it is gone. Its "new version" dots ping three times and then stay still (not at all with reduced motion), so an open profile screen no longer keeps a processor core busy. (Their [#378](https://github.com/SinaXhpm/submarine/pull/378); [#283](https://github.com/paulm981/Submarine/issues/283))
- **The window opens a little sooner** when the temp folder holds a lot: the clean-up of files left from earlier runs now happens beside it, not before it. (Their [#380](https://github.com/SinaXhpm/submarine/pull/380); [#283](https://github.com/paulm981/Submarine/issues/283))
- **On Windows, the app's file properties name Sina Xhpm as its publisher,** as Settings › Apps already did. (Their [#375](https://github.com/SinaXhpm/submarine/pull/375); [#283](https://github.com/paulm981/Submarine/issues/283))
- **The profile screen asks GitHub about a new version once while the app runs,** not again after every Lock. "Check for updates" always asks, and its answer is kept too. (Their [#379](https://github.com/SinaXhpm/submarine/pull/379); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Settings › Help has a new Updates card, with "Tell me about beta versions"** (off at first). Fork releases aren't betas, so you're told about every one with it on or off. The fork's own card beside it is now called **Fork releases**; Watch the original project is there. (Their [#385](https://github.com/SinaXhpm/submarine/pull/385); [#283](https://github.com/paulm981/Submarine/issues/283))
- **The app starts a little sooner:** most of the main window's code now loads while the profile screen waits for your password. (Their [#381](https://github.com/SinaXhpm/submarine/pull/381); [#283](https://github.com/paulm981/Submarine/issues/283))
- **The Info panel works on OpenWrt and Alpine.** Processes, memory, the host name and file owners now show there, and the panel finds `iptables`, `nft`, `ufw` and `ip` in the system folders a normal login's PATH leaves out. (Their [#387](https://github.com/SinaXhpm/submarine/pull/387); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Services lists OpenRC's services (Alpine) and OpenWrt's init scripts, with Start, Stop and Restart.** Where your login may not do it, they run as root through sudo or dzdo, asking for your password when needed, as on systemd. On a server with neither, a failed action shows the server's own words. (Their [#387](https://github.com/SinaXhpm/submarine/pull/387); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Disconnect stops everything the tab had running.** Docker's live logs, Live Edit watchers, and archive and extract jobs end with the tab. Each kept the connection open, and `docker logs -f` went on running on the server. Kept tmux and screen sessions on the server are left as they are. (Their [#388](https://github.com/SinaXhpm/submarine/pull/388); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Locking the profile, or reloading the window, stops every folder mirror, Live Edit watcher and Docker log stream,** and a reload closes FTP tabs too. Unsent Live Edit changes are kept in **Submarine unsent edits**, as before. (Their [#388](https://github.com/SinaXhpm/submarine/pull/388); [#283](https://github.com/paulm981/Submarine/issues/283))
- **A tab's port forwarding rules no longer come back on another profile's server.** Locking clears them, and stopping a remote forward now ends the connections it was carrying. (Their [#388](https://github.com/SinaXhpm/submarine/pull/388); [#283](https://github.com/paulm981/Submarine/issues/283))
- **When a connection drops, its logins to the jump host close with it,** instead of staying open until you press Reconnect. A login shared with other tabs stays for them. Ping still checks a server behind that jump host while it reboots: it keeps its own hold on the jump host while you're pinging. (Their [#388](https://github.com/SinaXhpm/submarine/pull/388); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Live Edit on an FTP tab uploads every save,** not only the first. (Their [#384](https://github.com/SinaXhpm/submarine/pull/384); [#283](https://github.com/paulm981/Submarine/issues/283))
- **You can now change the keyboard shortcuts, in Settings › Keyboard shortcuts.** A table lists the app's own shortcuts: next and previous tab, open a server, and the terminal's new, close, find, command history, clear, copy, paste and select all. Each can have several keys, or none, and goes back to its default with one click. A key that types, or that the system takes, is refused. The keys are kept on each device. (Their [#374](https://github.com/SinaXhpm/submarine/pull/374); [#283](https://github.com/paulm981/Submarine/issues/283))
- **The shortcuts start as the keys you already had:** Ctrl+Tab and Ctrl+Shift+Tab, Ctrl+Shift+W, Ctrl+Shift+K, Ctrl+Shift+Plus and the rest (⌘ on a Mac). Ctrl+Tab still steps through Home, the Broadcast tab, then the servers. Two keys are new: **Ctrl+Shift+T** (⌘T on a Mac) opens the + menu to open a saved server from anywhere, and **Ctrl+Insert** copies on Windows and Linux. (Their [#374](https://github.com/SinaXhpm/submarine/pull/374); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Three of Submarine's keys stay fixed:** **Ctrl+Shift+J** (jump to a tab by name), **Ctrl+Shift+L** (the AI side pane) and **Ctrl+Shift+P** (pause a Broadcast tile). The table won't give them to anything else, and says so under its list. Typing in a terminal is as fast as before: a plain key never reaches the table. (Their [#374](https://github.com/SinaXhpm/submarine/pull/374); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Android with a hardware keyboard:** a keyboard cover, or a USB or Bluetooth keyboard, puts the cursor in a new terminal straight away, and capitals and characters typed with Shift or AltGr now reach the terminal. Without one, the terminal still waits for a tap, so the on-screen keyboard doesn't come up unasked. (Their [#377](https://github.com/SinaXhpm/submarine/pull/377); [#283](https://github.com/paulm981/Submarine/issues/283))
- **A Library command can now be Secret.** Its text shows as dots in the Library and in a server's Library panel, and editing it has a Show button. A secret has Run but no Paste, and Run always asks first, with the text hidden until you press **Show command**. A secret is only hidden on screen: it's kept and synced like any other command, to everyone in a shared profile, not locked away like a saved password. Once it runs, it's in the server's shell history like anything you type. The AI tools can't read the Library, and a run isn't logged or kept in Submarine's command history. (Their [#356](https://github.com/SinaXhpm/submarine/pull/356); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Library commands can have tags**, typed as a list with commas (up to 20, each up to 32 characters). A server's Library panel filters by them, with chips for All, Secrets and each tag, and the Library's search finds tags too. You can also add commands and notes from a server's Library panel now. (Their [#356](https://github.com/SinaXhpm/submarine/pull/356); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Submarine is now based on the original project's 0.5.1,** with every change they've made up to it. Releases are numbered from **v0.5.1-fork.1**. On Windows the setup offers to update 0.5.0 to 0.5.1, and Android sees it as a newer version too. (Their [#389](https://github.com/SinaXhpm/submarine/pull/389); [#283](https://github.com/paulm981/Submarine/issues/283))
- **Faster startup script loading** ([#285](https://github.com/paulm981/Submarine/issues/285)): moved the fork's unlocked-only UI (`HomePane`, `TerminalView`, AI panels, `SessionTree`, `PingPanel`, bulk transfer, Broadcast controls) and regex highlight engine (`re2js`) out of the initial startup script into idle-preloaded lazy chunks, cutting the initial `index` bundle from `1,439 kB` (`418 kB` gzip) to `549 kB` (`165 kB` gzip).
- **Look before running a teammate-edited secret command** ([#286](https://github.com/paulm981/Submarine/issues/286)): in shared profiles, when a Secret Library command was last changed by someone else, **Run** stays disabled in the confirmation box until you click **Show command**, and the box displays who changed it and when. Your own secret commands run as before.
- **Add to the Library from a server's tab.** A server's Library panel has a **+** that adds a command, a secret command or a note right there. A new command is for this server unless you pick **All servers**. (Their [#392](https://github.com/SinaXhpm/submarine/pull/392); [#287](https://github.com/paulm981/Submarine/issues/287))
- **Tabs show what a program calls its terminal,** such as the folder you're in or the file you're editing, after the tab's name: `web-01 · ~/logs`. The name always comes first, and a long title is cut, with all of it in the hover text. It comes from the server, so hidden and right-to-left characters are taken out, and a title longer than 4,096 characters is ignored. **Show program titles on tabs** in Settings › Terminal turns it off. (Their [#393](https://github.com/SinaXhpm/submarine/pull/393); [#287](https://github.com/paulm981/Submarine/issues/287))
- **A server's tab can open without connecting** when you unlock the profile. The server form's Autostart switch is now **At startup**: Don't open, Open the tab, or Open and connect (SSH only, as before). A tab that opened this way waits with **Connect** and **Close** until you connect it there, from its menu, or by opening the server from the session tree, the server list, Broadcast or the AI's Share. Closing it, or quitting or locking, never asks about it, since it has no connection to end. (Their [#394](https://github.com/SinaXhpm/submarine/pull/394); [#287](https://github.com/paulm981/Submarine/issues/287))
- **Change the text size without opening Settings:** pinch a terminal, use Ctrl + wheel over it (⌘ + wheel or a trackpad pinch on a Mac), or the − and + keys on a phone's key bar. It's the size in Settings, so every terminal follows. Over a terminal, Ctrl + wheel now changes the size instead of scrolling. (Their [#395](https://github.com/SinaXhpm/submarine/pull/395); [#287](https://github.com/paulm981/Submarine/issues/287))
- **Closing the app no longer leaves its profile locked.** With "A copy in a folder" on and a slow cloud drive, opening the app again could say the profile was open in another window. Now the app lets go of the profile as soon as its last save is done, then waits up to 5 seconds for the copy to arrive in the folder. (Their [#401](https://github.com/SinaXhpm/submarine/pull/401); [#288](https://github.com/paulm981/Submarine/issues/288))
- **Copy and paste files through the built-in Remote Desktop client.** With "Share the clipboard" on, files copied on the server can be pasted on this computer, and files copied here can be pasted on the server. A copy over 100 MB waits until you press "Bring them here". Nothing of this computer goes to the server unless you paste there. (Their [#409](https://github.com/SinaXhpm/submarine/pull/409); [#288](https://github.com/paulm981/Submarine/issues/288))
- **A click beside the "file exists" prompt no longer cancels the upload or download.** Its buttons, its × and Escape still answer it. (Their [#414](https://github.com/SinaXhpm/submarine/pull/414); [#288](https://github.com/paulm981/Submarine/issues/288))
- **On Windows, a paste waits a little longer when another app is holding the clipboard,** up to half a second, before it says "Another app is using the clipboard." The clipboard is now read by the original project's code, which does what the fork's did. (Their [#418](https://github.com/SinaXhpm/submarine/pull/418); [#288](https://github.com/paulm981/Submarine/issues/288))
- **Session logs: a terminal's output saved to a file while the session runs.** Off unless you turn it on, in Settings › Terminal: "Text only" (what you'd read on the screen) or "All output" (everything, escape codes too), a folder (empty is "Submarine logs" in your Documents), and a file name with PuTTY's codes such as `&S &Y-&M-&D &T.log`. A server's form can choose for that server, on this device only. It works for SSH, container and telnet terminals, not Home's local shells, and not on phones. The terminal says where it's logging, or why it can't. (Their [#403](https://github.com/SinaXhpm/submarine/pull/403); [#288](https://github.com/paulm981/Submarine/issues/288))
  - **A log holds whatever the screen showed.** That includes a password a prompt echoed, anything a server printed (a `cat .env`), and a secret Library command's text once the shell echoes it. A password typed at a prompt that doesn't echo (sudo, ssh, the root password) isn't in it.
  - On Linux and macOS, only you can read a log: it's made readable by you alone, and so are the folders made for it. A folder or log that was already there keeps its own permissions.
  - A log stops at 1 GB, with a line in the file and in the terminal saying so. The terminal goes on; only the log stops.
  - A name that would leave the log folder isn't used, and on Windows neither is a name Windows keeps for a device, such as `NUL` or `CON`. The terminal says why.
  - A slow folder never slows the terminal: what the log can't keep up with is left out, and the log says how much.
- **Select and copy terminal text by touch.** On a phone or a touch screen, a long press on text selects its word, with a handle at each end and a bar with Copy, Paste and Select all. Drag a handle, or keep the finger down and move it, to change the selection; held past the top or bottom, it scrolls. A tap ends it. A long press on an empty spot still shows only Paste. On Android the keyboard no longer pops up over the selection. Paste goes through the same checks as a right-click paste, so it still asks before pasting several lines. (Their [#405](https://github.com/SinaXhpm/submarine/pull/405); [#288](https://github.com/paulm981/Submarine/issues/288))
  - It works in a terminal shown in the AI side pane too.
- **On a Mac, a right-click on a file name in a terminal opens the file-path menu** (Paste, Copy path, Edit locally), as it does on Windows and Linux. Before, a right-click on a Mac always pasted. Elsewhere it still pastes. (Their [#405](https://github.com/SinaXhpm/submarine/pull/405); [#288](https://github.com/paulm981/Submarine/issues/288))
- **Servers that ask for a one-time code after the password now log in.** A server that takes a password and then a code (Google Authenticator through PAM, say) used to fail as if the password were wrong. Now the password you saved or typed answers the server's password question, so it isn't asked twice, and then the code is asked. A wrong password is asked for again with "The password was rejected", up to three times. Jump hosts do the same. (Their [#417](https://github.com/SinaXhpm/submarine/pull/417); [#288](https://github.com/paulm981/Submarine/issues/288))
  - **Save password** still saves only the first password a server asks for. When you're asked again after a wrong one, the tick is there again. A server that asks for a second, different password after the first gets no tick for it, so it never replaces a saved login other servers share.
  - A connection that can't ask you anything (a tab's SFTP or port forwarding connection, a terminal's own login) still stops at the code. Monitoring still can't watch a server that asks for a code.
  - On a server that takes both kinds of login without a code, a wrong saved password is now tried twice before you're asked for it.
- **A light look.** Pick a light background in Settings › General, or one of the new presets Snow, Paper and Silver, and the whole interface turns light: text, tabs, panels, menus and dialogs, the fork's own screens too (the session tree, Kept sessions, Push and pull files, the AI panel and side pane, the server form). Terminals and remote desktops keep their own colors, and so does what's drawn over a terminal, a terminal docked in the AI side pane included. The dark look is unchanged. (Their [#415](https://github.com/SinaXhpm/submarine/pull/415); [#288](https://github.com/paulm981/Submarine/issues/288))
- **A folder mirror can take only some files, go one way, or run once.** "Only these" and "Skip these" take patterns such as `*.sql`, `db/`, `backups/**/*.sql`, or a word anywhere in the path; the server's form has the same fields. A mirror can copy both ways, only up to the server, or only down from it: down runs once and never writes to the server. Any mirror can run once: it copies what the preview lists, then stops. (Their [#416](https://github.com/SinaXhpm/submarine/pull/416); [#288](https://github.com/paulm981/Submarine/issues/288))
  - Each list takes at most 100 patterns, each at most 512 characters. A mirror with more says so and doesn't start: a saved mirror syncs with a shared profile, so its lists can come from someone else.
  - A mirror down from the server still never puts a file in a folder that runs programs at login.
  - Removing a skipped folder on this computer no longer removes it on the server. A failed mirror keeps its error until you dismiss it. On Windows, a mirror started from its saved card no longer gets a second card.
- **Submarine is now based on the original project's 0.5.2,** with every change they've made up to their #419. Releases are numbered from **v0.5.2-fork.1**. On Windows the setup offers to update an older version to 0.5.2, and Android sees it as a newer version too. (Their [#410](https://github.com/SinaXhpm/submarine/pull/410); [#288](https://github.com/paulm981/Submarine/issues/288))
- **Releases run on demand.** Merging changes to `main` no longer triggers a release build automatically; releases are built and published only when triggered from the Actions tab. ([#289](https://github.com/paulm981/Submarine/issues/289))
- **Fewer read-only AI prompts:** at **Run commands that only read**, `&&` chains of read-only commands, `2>/dev/null`, `2>&1`, `docker compose` status/logs, `sed -n <range>p`, safe `jq` filters, and read-only `git` commands now run without asking. ([#290](https://github.com/paulm981/Submarine/issues/290))
- **AI approval fatigue reductions** ([#291](https://github.com/paulm981/Submarine/issues/291)): added a 15-minute non-root temporary approval option on pending command cards (`non-root 15m` badge with one-click end), smart `prefix *` rule pattern suggestions and server/folder scope selection when adding allow rules from a card, starter allow-rule presets (`System & Logs`, `Docker`, `Network`) in the trust editor, and one-click batch approval for waiting read-only requests in the AI panel.
- **The AI's `git status`, `git diff`, `git log` and `git show` ask again** at "Run commands that only read". A project's own git settings can make them start a program, so they aren't only reading. `git rev-parse`, `git describe` and `git branch` still run without asking. ([#302](https://github.com/paulm981/Submarine/issues/302))
- **Remmina from Flathub** ([#303](https://github.com/paulm981/Submarine/issues/303)): "Open in RDP app" on Linux finds and launches Remmina installed via Flatpak/Flathub (`org.remmina.Remmina` with `--file-forwarding`) when no system `remmina` binary is on `PATH`.
- **Security:** In a shared profile, a secret Library command whose text arrived by sync now waits for **Show command** regardless of the `edited_by` name or device tag carried by the sync record, and clears once edited locally or run after revealing the matching text ([#304](https://github.com/paulm981/Submarine/issues/304))
- **Root (`dzdo` / `sudo`):** Try passwordless root shells (`dzdo su -`, `sudo su -`) even when `-n -l` reports that a password is required (for example when `dzdo su -` is `NOPASSWD` while direct commands or `-l` ask for authentication), instead of prompting unnecessarily ([#309](https://github.com/paulm981/Submarine/issues/309))
- **Upstream sync (`SinaXhpm/submarine` [#422](https://github.com/SinaXhpm/submarine/pull/422), [#433](https://github.com/SinaXhpm/submarine/pull/433)):** Added per-server **"Use an SSH agent (1Password…)"** login using 1Password, Bitwarden (including Vaultwarden accounts synced into Bitwarden Desktop), Pageant, or `ssh-agent` keys across connections, SFTP, forwards, jump hosts, and monitoring, plus Remmina Snap Store support on Linux ([#312](https://github.com/paulm981/Submarine/issues/312))
- **An allow rule for a command that only reads keeps to reading.** The AI's starter rules `journalctl -n *` and `systemctl status *` no longer let it delete logs (`--vacuum-size`) or reach another server (`-H`) without asking, and neither does a rule of your own like `cat *` for a file that usually holds secrets. Rules for other commands, such as `git *`, work as before. `ping -c 1 *` is no longer in the Network starter rules. ([#320](https://github.com/paulm981/Submarine/issues/320))

## v0.5.0-fork.16

- **A new Windows installer.** `Submarine-windows-x64-setup.exe` is now the original project's own setup: one window in Submarine's look and your language, in place of the old step-by-step wizard. It installs for you alone, with no administrator prompt, into the same folder as before, so running it over an installed copy updates that copy: your profiles, settings and shortcuts stay. If Submarine is open, it asks before closing it. The uninstaller, under Apps in Windows Settings, has the same look, and deletes your profiles and settings only if you tick that box. On each update it says version 0.5.0 is already installed and offers **Reinstall**, since to Windows every 0.5.0 release is the same version. It installs the new one all the same. The installer still isn't signed, so Windows may ask once before it runs (**More info**, then **Run anyway**). (Their [#370](https://github.com/SinaXhpm/submarine/pull/370); [#280](https://github.com/paulm981/Submarine/issues/280))

## v0.5.0-fork.15

- **A right click in a program that uses the mouse goes to that program only.** In htop, mc or vim with the mouse on, a right click used to reach the program and paste your clipboard into it too, where a copied line ending in a line break could run. Now only the program gets it. Hold Shift and right-click (Option on a Mac) to paste there, or to open the menu on a file name. In a plain shell, right-click pastes or opens the file-name menu as before. (Their [#371](https://github.com/SinaXhpm/submarine/pull/371); [#280](https://github.com/paulm981/Submarine/issues/280))
- **Shift+drag copies in a program that uses the mouse.** It selected the text but didn't copy it, and the selection vanished when you let go. Now it's copied and stays on screen. (Their [#371](https://github.com/SinaXhpm/submarine/pull/371); [#280](https://github.com/paulm981/Submarine/issues/280))
- **On a PC with a touch screen, a new terminal takes the keyboard again.** You could open a terminal and find your typing went nowhere until you clicked in it. Now it's ready to type in, unless you last tapped the screen with a finger. (Their [#368](https://github.com/SinaXhpm/submarine/pull/368); [#280](https://github.com/paulm981/Submarine/issues/280))
- **On a touch screen, a finger's swipe scrolls programs as the mouse wheel does**: less, vim, tmux with the mouse on, and Claude Code's full-screen view. A long press shows a **Paste** button, and only a tap on it pastes. (Their [#373](https://github.com/SinaXhpm/submarine/pull/373), [#364](https://github.com/SinaXhpm/submarine/pull/364); [#280](https://github.com/paulm981/Submarine/issues/280))
- **Text copied on a remote desktop (RDP, VNC) reaches your clipboard only while Submarine is the app in front**; otherwise it waits in the tab's "Copy it here" bar. Ctrl+Shift+click on a Wall tile or a telnet tab goes to the terminal, since no terminal can be opened from there. On Android, reading a clipboard that holds a file no longer holds up the app. (Their [#363](https://github.com/SinaXhpm/submarine/pull/363); [#280](https://github.com/paulm981/Submarine/issues/280))

## v0.5.0-fork.14

- **Monitoring logs in with your ssh-agent's keys** for a server with no saved password or key, when "Use keys from an ssh-agent" is on in Settings. It works through a jump host too: the jump host, if nothing is saved for it either, logs in with the agent's keys as well. Security keys are never offered, since nobody is there to touch them. An agent that refuses or doesn't answer in time isn't asked again for that server until you pause and resume it, so its prompts don't keep coming back. `IdentityAgent` and `IdentitiesOnly` in `~/.ssh/config` are respected. (Their [#361](https://github.com/SinaXhpm/submarine/pull/361); [#275](https://github.com/paulm981/Submarine/issues/275))

## v0.5.0-fork.13

- **Servers whose login shell is csh, tcsh or fish work in the Info panel and in monitoring.** The app's own scripts now always run in sh, whatever the server's login shell, as Docker and root (sudo, dzdo) already did. On csh and tcsh, opening the Info panel as root could rename the server to "2"; it no longer does. The OS badge shows on those servers too, and still on Windows ones. Each script the app sends has a time limit, so a server that stops reading can't hold it up. (Their [#357](https://github.com/SinaXhpm/submarine/pull/357); [#275](https://github.com/paulm981/Submarine/issues/275))

## v0.5.0-fork.12

- **Jump to a tab by name is now Ctrl+Shift+J.** It was Ctrl+Shift+K, which now clears the terminal, as in the original project. Ctrl+Shift+J opens All tabs with its search ready, as Ctrl+Shift+K did. (Their [#294](https://github.com/SinaXhpm/submarine/pull/294); [#275](https://github.com/paulm981/Submarine/issues/275))
- **Ctrl+Shift+K clears the terminal** (Cmd+Shift+K on a Mac), and so does **Clear terminal** in a terminal tab's right-click menu. It clears the screen and scrollback in the app only, keeps the line you're typing on, and sends nothing to the server. It does nothing while a full-screen program like vim or htop runs. (Their [#294](https://github.com/SinaXhpm/submarine/pull/294); [#275](https://github.com/paulm981/Submarine/issues/275))
- **Ctrl+Shift+W closes the terminal you're in** (Cmd+Shift+W on a Mac). On a server's last terminal it closes the server's tab, the same way as the tab's ×: it asks "Close this session?" first while it's connected, unless you've turned that question off. Once a terminal's shell has ended, plain Ctrl+W closes it too. (Their [#340](https://github.com/SinaXhpm/submarine/pull/340); [#275](https://github.com/paulm981/Submarine/issues/275))
- **Ctrl+Shift+Plus opens another terminal** on the same server. Once a terminal's shell has ended, plain Ctrl+Plus does too. (Their [#340](https://github.com/SinaXhpm/submarine/pull/340); [#275](https://github.com/paulm981/Submarine/issues/275))
- **Ctrl+Shift+click in a terminal opens another terminal** on the same server (Cmd+Shift+click on a Mac), even while a program like htop or vim has the mouse. (Their [#358](https://github.com/SinaXhpm/submarine/pull/358); [#275](https://github.com/paulm981/Submarine/issues/275))

## v0.5.0-fork.11

- **"Report this reply" in the AI chat goes to this fork.** It copies the reply to your clipboard and opens a new issue on the fork's GitHub, where you paste it and say what's wrong. It used to open the original project's issue page. The reply is never put in the page's address, and nothing is sent until you submit the issue. (Their [#343](https://github.com/SinaXhpm/submarine/pull/343); [#275](https://github.com/paulm981/Submarine/issues/275))
- **Remote Desktop: open the shared folder on the server.** The RDP tab's Files panel says where your shared folder is on the server ("<name> on Submarine" in This PC, or thinclient_drives with xrdp). "Open it on the server" opens Run there and types the folder's address, leaving Enter to you. The server form's hint names the folder too. (Their [#365](https://github.com/SinaXhpm/submarine/pull/365); [#275](https://github.com/paulm981/Submarine/issues/275))
- **More buttons and labels in sentence case.** Add password, Add key, Port forwarding, New folder, the monitor's settings and chart labels, Docker's clean-up choices and others in the original project's screens. (Their [#348](https://github.com/SinaXhpm/submarine/pull/348); [#275](https://github.com/paulm981/Submarine/issues/275))
- **On Android:** copy and paste work, a held arrow on the key bar keeps the keyboard up, the session list no longer reopens after its last session closes, and the keep-alive notification shows only while a connection is open. (Their [#343](https://github.com/SinaXhpm/submarine/pull/343), [#345](https://github.com/SinaXhpm/submarine/pull/345), [#347](https://github.com/SinaXhpm/submarine/pull/347), [#362](https://github.com/SinaXhpm/submarine/pull/362); [#275](https://github.com/paulm981/Submarine/issues/275))

## v0.5.0-fork.10

- **A dialog shows which button Enter will press.** The focused button now has a clear ring. In the question before pasting several lines, Cancel is the default and now looks it: press Tab, then Enter, to paste. ([#273](https://github.com/paulm981/Submarine/issues/273))

## v0.5.0-fork.9

- **SSH tabs behind the same jump host can share their logins to it.** Turn on **Share logins between tabs** in Settings › Servers & sessions › Jump hosts, and a folder of servers behind a jump host logs in to it a few times instead of once per tab: one login at first, another for every two tabs, up to **Logins per jump host** (8 unless you change it), so a one-time code is asked once per login. It's off unless you turn it on: a big dump (a `cat` of a large file) through a shared login scrolls about half as fast on a ~40 ms link, and a jump host that records sessions sees the tabs on one login as one. **Logins per jump host** was **Logins at a time per jump host**, and keeps its number. ([#237](https://github.com/paulm981/Submarine/issues/237))

## v0.5.0-fork.8

- **The prompt shows at once after a long listing.** With highlighting on, the prompt after a big burst of output (a long `ls`, a `cat`) no longer waits a moment before it appears. ([#268](https://github.com/paulm981/Submarine/issues/268))
- **"AI approval…" is now "Claude Code & Codex approval…"** in the session tree's menu, so it isn't mistaken for the server card's "AI permission level…", which is for the original project's AI and agents such as AGY. ([#269](https://github.com/paulm981/Submarine/issues/269))

## v0.5.0-fork.7

- **The AI tools never see hidden characters in server output.** What Claude Code or Codex gets from a server no longer holds invisible Unicode "tag" characters, a known way to hide instructions for a model, or terminal escape codes, and a password an escape code splits is still hidden from it. What you see doesn't change. ([#267](https://github.com/paulm981/Submarine/issues/267))

## v0.5.0-fork.6

- **An SSH terminal shows what you type sooner.** A key's echo goes to the screen at once instead of waiting about 8 ms for more output, as in Home's shells since #234. Long output and floods are still grouped as before. ([#265](https://github.com/paulm981/Submarine/issues/265))

## v0.5.0-fork.5

- **Remote Desktop uses your keyboard layout.** The built-in RDP client tells the server this computer's default layout (the first in Windows' language list), so keys type what they say on a non-US keyboard. (Their [#344](https://github.com/SinaXhpm/submarine/pull/344); [#263](https://github.com/paulm981/Submarine/issues/263))

## v0.5.0-fork.4

- **Buttons and small headings in sentence case.** "Add server", not "ADD SERVER", across the original project's screens, in a slightly larger, semibold type. Protocol badges, status chips and key caps keep their capitals. The fork's own screens follow in a later release. (Their [#341](https://github.com/SinaXhpm/submarine/pull/341); [#256](https://github.com/paulm981/Submarine/issues/256))
- **A copy of a profile in a folder you choose.** On a computer, the profile's page has a new card, "A copy in a folder": after each save, the profile's encrypted file is also written to the folder, say in OneDrive, for Import on your other computers. It's a copy, not sync, and sits beside "Sync through your own storage". A copy imported on a computer that already syncs that profile through your own storage doesn't sync too, and says why. (Their [#342](https://github.com/SinaXhpm/submarine/pull/342); [#256](https://github.com/paulm981/Submarine/issues/256))

## v0.5.0-fork.3

- **Browser-style tabs, and a + to open a server from anywhere.** The open tab joins the toolbar under it, with a line on top in the server's colour; Home and Broadcast's tabs look the same. The + after the last tab lists your saved servers: type to narrow it, Enter to open one. A middle click closes a tab, asking first, as the ×, unless you chose "Don't ask again". Dragging tabs, Ctrl+Tab through Home, Broadcast and your servers, and All tabs work as before; inside a remote desktop, Ctrl+Tab stays with the remote. Compact tabs now makes the tabs narrower. (Their [#339](https://github.com/SinaXhpm/submarine/pull/339); [#256](https://github.com/paulm981/Submarine/issues/256))

## v0.5.0-fork.2

- **Server cards show the kind of connection, and a dot while the server's tab is open.** Each card has an icon for SSH, telnet, RDP, VNC or FTP in the server's own colour (or the OS logo, once the server has reported its OS), a badge for the kind, and user@host. The search, the grid-or-list switch and the buttons share one row at the top. The list view, also new, lists name, address, type and the tab's state; the app remembers your choice on this computer. Press / to search. (Their [#338](https://github.com/SinaXhpm/submarine/pull/338); [#256](https://github.com/paulm981/Submarine/issues/256))

## v0.5.0-fork.1

- **Based on the original project's 0.5.0.** Releases are now numbered `v0.5.0-fork.1`, `v0.5.0-fork.2` and so on. ([#254](https://github.com/paulm981/Submarine/issues/254))

## v0.4.0-fork.85

- **AGY and other AI agents can work on your servers.** Turn on Settings › AI tools › AI agents and paste its snippet into the agent's MCP settings: the agent asks with a purpose, and you pick the server, what it may do and for how long on a card in Submarine. It never gets passwords, keys or server addresses. Claude Code and Codex from Home keep working as before. There's also a built-in AI assistant in a server's tab, using your own provider key; both are off until you turn them on. ([#252](https://github.com/paulm981/Submarine/issues/252))

## v0.4.0-fork.83

- **Feedback opens an issue on this fork's GitHub.** Settings › Help › Send feedback, the profile list's Feedback and Suggest a fix open a new issue in your browser; nothing is sent until you submit it there. ([#249](https://github.com/paulm981/Submarine/issues/249))

## v0.4.0-fork.82

- **The tab you're on stays in view.** With many tabs open, the one you pick, or a new one, scrolls into view, and arrows over an end of the tab strip show there are more past it. ([#248](https://github.com/paulm981/Submarine/issues/248))
- **An interface font.** Settings › General › Interface font changes the app's own text; paths and file names in columns follow the terminal font. ([#248](https://github.com/paulm981/Submarine/issues/248))

## v0.4.0-fork.81

- **FTP and FTPS servers.** Add one like any server; it opens in a file view, from the grid, the session tree or Quick Connect. Import also reads FileZilla's site list. Broadcast and the AI skip FTP servers, and a teammate's switch of one of your servers to plain FTP, which sends the password in clear text, waits for your OK. ([#246](https://github.com/paulm981/Submarine/issues/246))

## v0.4.0-fork.80

- **A reconnect shows what it's doing.** When a session drops, the banner shows each attempt's steps (reaching the server, securing the connection, logging in), where a failed attempt stopped, and how long until the next. ([#244](https://github.com/paulm981/Submarine/issues/244))

## v0.4.0-fork.79

- **The app in 15 languages.** Settings › General › Language picks one; it follows your system at first. The fork's own screens (the session tree, the AI panel, the fork's Settings cards) stay in English for now: choose English to avoid a mix. ([#242](https://github.com/paulm981/Submarine/issues/242))

## v0.4.0-fork.78

- **A server whose name has a dead address still connects.** When a name stands for several addresses and the first never answers, the next is tried after a quarter second instead of failing, which on Windows took about 21 seconds. This covers SSH, jump hosts, proxies, Remote Desktop, VNC, telnet and Monitoring. An HTTP proxy no longer loses the server's first words. ([#238](https://github.com/paulm981/Submarine/issues/238))
- **Dragging across blank cells no longer copies spaces** over what's on your clipboard. ([#238](https://github.com/paulm981/Submarine/issues/238))

## v0.4.0-fork.77

- **A Home terminal shows what you type sooner.** The echo of each key used to wait about 8 ms before reaching the screen; now it goes at once. Big bursts of output are still grouped as before, so a flood doesn't slow the app down. Tests now check that typing and output stay this fast. ([#234](https://github.com/paulm981/Submarine/issues/234))

## v0.4.0-fork.76

- **Root through `dzdo su -` comes before sudo.** On servers where you get root with `dzdo su -`, the AI's root requests use dzdo, and its card asks for your own password for the login, not a root password. sudo is asked only where dzdo isn't there or can't give root, so it never gets a password dzdo turned down. SFTP root mode, the Info panel and Docker look in the same order, and dzdo is found in Centrify's own folders too. When root can't be had, the AI is told why, and not to type sudo, dzdo or su itself. ([#232](https://github.com/paulm981/Submarine/issues/232))

## v0.4.0-fork.75

- **Pick which server to share when several have the name.** When the AI asks for a server by a name more than one of your saved servers has, its card lists them, each with its folder and host and whether it's open now, and you share the one you mean. One that's open now is at the top, with **Use this one (open now)**: it's shared from its tab straight away. Nothing is shared until you click. The AI hears nothing about the list. ([#230](https://github.com/paulm981/Submarine/issues/230))

## v0.4.0-fork.74

- **Connections can be left alone.** Settings › Servers & sessions has **Send keepalives** and **Reconnect automatically**, both on as before; a server can have its own choice in its form. With reconnecting off, a dropped session stays down until you press Reconnect, and a kept session is waiting for you when you do. A server that says why it closed the connection has its reason in the banner. (Their [#310](https://github.com/SinaXhpm/submarine/pull/310); [#227](https://github.com/paulm981/Submarine/issues/227))
- **Forms ask before losing your changes.** Closing the server, login, SSH key, command or note form with unsaved changes asks Save, Discard or Keep editing; with none it closes at once. A session tab's right-click menu has **Edit server**, and a double-click can no longer answer a question by accident. (Their [#311](https://github.com/SinaXhpm/submarine/pull/311) and [#312](https://github.com/SinaXhpm/submarine/pull/312); [#227](https://github.com/paulm981/Submarine/issues/227))
- **Typing in the terminal is steadier.** Keys typed fast, or while the shell is still opening, arrive in order instead of being lost. Ctrl+- and Ctrl+/ undo in bash, zsh and Emacs. A held arrow key in nano no longer runs on, the terminal takes the keyboard back when a tool panel closes, and Option+drag selects inside mouse programs on a Mac. (Their [#306](https://github.com/SinaXhpm/submarine/pull/306), [#307](https://github.com/SinaXhpm/submarine/pull/307), [#308](https://github.com/SinaXhpm/submarine/pull/308), [#313](https://github.com/SinaXhpm/submarine/pull/313) and [#315](https://github.com/SinaXhpm/submarine/pull/315); [#227](https://github.com/paulm981/Submarine/issues/227))
- **Security keys named in `~/.ssh/config` log in** through the ssh-agent, and the log says when the key wants a touch or its PIN. (Their [#309](https://github.com/SinaXhpm/submarine/pull/309); [#227](https://github.com/paulm981/Submarine/issues/227))
- **Safer and easier on a phone.** The vault's temporary data stays in memory, only real web addresses open in the browser, and the controls on a phone have bigger touch areas. (Their [#300](https://github.com/SinaXhpm/submarine/pull/300) and [#302](https://github.com/SinaXhpm/submarine/pull/302); [#227](https://github.com/paulm981/Submarine/issues/227))

## v0.4.0-fork.73

- **Broadcast is one tab.** While Broadcast is on, its servers' tabs fold into one Broadcast tab. A tile's "Open this session in its own tab" pops that server out of Broadcast, back into its own tab. The ✕ on the Broadcast tab ends Broadcast and brings every tab back; the sessions stay connected. ([#224](https://github.com/paulm981/Submarine/issues/224))

## v0.4.0-fork.72

- **Broadcast to a folder.** Right-click a folder in the session tree and pick Broadcast to all in this folder, or select servers and pick Broadcast to N selected: they open side by side on the Wall, and what you type goes to all of them. A folder is the saved group: no separate list to keep. ([#218](https://github.com/paulm981/Submarine/issues/218))

## v0.4.0-fork.71

- **Broadcast: Send a set of commands to all.** Send… on Broadcast's bar opens a box for a set of commands, typed into every server line by line, with Enter after the last one unless you untick it. It says how many servers get it and who's left out (paused, not connected, waiting for the next line) before anything goes, and keeps control keys and escape sequences out. ([#218](https://github.com/paulm981/Submarine/issues/218))

## v0.4.0-fork.70

- **Broadcast: a server that joins partway through a command waits for the next line.** Tick a server, or resume one, while a command is half typed, and it doesn't get the rest of that command: its tile says Next line until you press Enter (or Ctrl+C), and the bar counts it. So `rm -rf /tmp/x` never reaches a server as `/x`. ([#218](https://github.com/paulm981/Submarine/issues/218))

## v0.4.0-fork.69

- **Broadcast: type to one server, or pause one.** On Broadcast's Wall, the target button on a tile types to that server alone, until you press Type to all. The pause button (or Ctrl+Shift+P) leaves a server out until you resume it, and its tile says Paused. Ctrl-click or Shift-click pause buttons to pause or resume several at once. The bar says who you're typing to. ([#218](https://github.com/paulm981/Submarine/issues/218))

## v0.4.0-fork.68

- **Broadcast is one screen for many servers again.** Tick servers in the Broadcast menu, or All, and their terminals open side by side on the Wall; what you type in any of them goes to all of them. Ticking is turning it on, so there's no separate switch to forget after a restart, and unticking them all ends it and takes you back where you were. ([#218](https://github.com/paulm981/Submarine/issues/218))

## v0.4.0-fork.65

- **When the AI asks for a server, Stop still wins while it connects.** After you click Share, the card stays and says it's connecting; Don't share, Stop, or the AI withdrawing before the tab is up means it isn't shared. The AI side pane shows these cards and counts them, and only SSH servers are offered (not RDP, VNC or telnet), found by name ignoring case in any alphabet. ([#210](https://github.com/paulm981/Submarine/issues/210))
- **Editing a highlighting rule no longer turns it back on, or changes its color, behind your back.** A rule you turned off on another computer stays off when you edit it here, and a color from a newer version is kept unless you pick another. On Gruvbox Dark, "Bright blue" rules show in bright blue again. Highlighting also leaves alone a few more kinds of text a program colored itself. ([#211](https://github.com/paulm981/Submarine/issues/211))

## v0.4.0-fork.64

- **Right-click on a file name in a terminal edits the file shown, on the server shown.** The name is read as the terminal shows it, past wide characters (CJK, emoji) and across a long path that wraps onto the next row. Once your shell has gone on to another host with `ssh`, Edit locally isn't offered until it's back, and the menu says which server it edits on. A right-click on your prompt pastes again, and names in any alphabet get the menu. ([#209](https://github.com/paulm981/Submarine/issues/209))
- **Open terminal here goes to the folder after the server's on-connect commands,** so a `cd` or `sudo -i` among them no longer takes the terminal elsewhere or gets the `cd` as a password; and with WSL as your Home shell, it opens in the folder you picked. ([#209](https://github.com/paulm981/Submarine/issues/209))

## v0.4.0-fork.63

- **Broadcast: one slow server no longer holds up typing to the others, and a big paste reaches every server.** A server that falls behind, such as one still taking a large paste on a slow link, gets its keys on its own, in order, until it catches up, while the rest keep up. A paste over 1 MB used to reach only the server you were typing in; it now goes to all of them. Terminals waiting to open also open while the window is minimized. ([#205](https://github.com/paulm981/Submarine/issues/205))

## v0.4.0-fork.62

- **"Run commands that only read" closes holes that let a command write or reach a device.** `uniq - FILE` could overwrite a file; a path through `/proc/…/root` could open a device; a glob such as `/etc/shado?` got past the check for files that hold secrets; and `date -f`, `getent hosts`, `rpm -qp` and `journalctl --image` could set the clock, reach out or attach a disk. Each of these now asks. The level also runs commands by itself only where Submarine knows the server's OS and it isn't Windows; elsewhere only your allow list runs, and the server's marker says "allowed commands run". ([#206](https://github.com/paulm981/Submarine/issues/206))

## v0.4.0-fork.61

- **Regular-expression highlighting rules work again.** Your own rules can be regular expressions once more, run on RE2, which doesn't backtrack: an expression too big to run on every line is refused when you add it, and one that's still slow on real output is turned off rather than freezing the window. `^` and `$` mean the start and end of the terminal's line, even where a program colors part of it. An expression RE2 can't run (with a back-reference `\1` or a lookaround) says why when you add it, and a synced rule this computer can't use says so in the list. ([#49](https://github.com/paulm981/Submarine/issues/49))

## v0.4.0-fork.60

- **Highlighting follows terminal programs more closely, and keeps its colors on Solarized.** Text after a program saves and restores its colors (as `less` and `vim` do on exit), or after some rarer escape sequences, is highlighted or left alone correctly. On Solarized, whose bright colors are grays, bright highlights show in their normal color. ([#49](https://github.com/paulm981/Submarine/issues/49))
- **Your highlighting rules no longer lose edits.** Turning a rule on or off changes only that, not an edit made on another computer; Enter can't add a rule twice; a rule deleted on another computer isn't shown, and saving it says it was deleted. ([#49](https://github.com/paulm981/Submarine/issues/49))

## v0.4.0-fork.59

- **Right-click a file name in a terminal** to copy its path or edit it in your editor (Live Edit). Paste is still the first entry, and right-click anywhere else pastes as before. ([#40](https://github.com/paulm981/Submarine/issues/40))

## v0.4.0-fork.58

- **Typing with Broadcast on to many servers sends each key once.** Every key you type went to the app's backend once per server: 36 servers, 36 calls for each key. Now each key goes once, to all of them together, in order, so typing keeps up on Windows. ([#127](https://github.com/paulm981/Submarine/issues/127))

## v0.4.0-fork.57

- **Open terminal here.** Right-click a folder in SFTP to open a terminal in it: on the server, a new terminal that goes to that folder; on your computer, a Home terminal that starts there. ([#72](https://github.com/paulm981/Submarine/issues/72))

## v0.4.0-fork.56

- **The AI can ask for a server by name.** Say "check staging-api" while it isn't shared, and a card asks you **Share it?**: Share opens its tab and shares it once it's connected, under its own approval level. The AI never gets a list of your servers, and can't tell a name you don't have from one you said no to. ([#196](https://github.com/paulm981/Submarine/issues/196))

## v0.4.0-fork.55

- **The AI knows each server's OS,** from the badge Submarine already shows, so it writes commands for the right system. ([#193](https://github.com/paulm981/Submarine/issues/193))
- **"Try on web1 first" on a request for several servers.** It runs on one server, and you see its result before you allow the rest. ([#193](https://github.com/paulm981/Submarine/issues/193))

## v0.4.0-fork.54

- **Many terminals open without freezing the window.** Opening a Wall of 36 terminals, or starting a profile with many servers, held the window for seconds. Terminals now open a few at a time, the one you're looking at first, and share what they measure of the font, so the window keeps answering while the rest catch up. ([#127](https://github.com/paulm981/Submarine/issues/127))

## v0.4.0-fork.53

- **A new AI level: Run commands that only read, ask before changes.** The AI can look around a server without asking: `ps aux | grep nginx`, `df -h`, `journalctl -u nginx`, `systemctl status`, `docker logs`. Anything that changes things still asks, and so do root, copies, anything that reaches out (`curl`, `ping`) and reading files that usually hold secrets, such as `.env` or `.ssh`. Submarine decides from a list of programs it knows only read, never the AI. **Run anything** stays as it is, for lab servers. ([#190](https://github.com/paulm981/Submarine/issues/190))

## v0.4.0-fork.49

- **The AI tools' connection speaks the newest version of MCP, the protocol AI tools use (2026-07-28), and still the older ones.** Nothing changes in how you use it: AI tools built for the new version connect without the old opening exchange, and get the same tools and guidance. ([#177](https://github.com/paulm981/Submarine/issues/177))

## v0.4.0-fork.48

- **The AI can follow a log while it works.** It asks once to follow a command such as `journalctl -u nginx -f`, on the same card as any command, and then reads what's new every few seconds instead of waiting for the command to time out. The AI panel shows each follow while it runs, with Stop. It also stops after 30 minutes the AI doesn't read it, after 2 hours, or when access ends, and the AI gets the output with known secrets hidden. ([#179](https://github.com/paulm981/Submarine/issues/179))

## v0.4.0-fork.47

- **The AI knows up front what it may do on each server.** When it asks Submarine what's shared, it now hears, for each server, whether you're asked each time, only your allowed commands run, or anything runs, along with the folders it may copy into and the limits. It no longer has to find out by being refused, and it's told to ask again after a refusal, since you can change settings while it works. It never hears your allow rules. ([#176](https://github.com/paulm981/Submarine/issues/176))

## v0.4.0-fork.46

- **What a server prints reaches the AI marked as the server's words, not instructions.** A log line that tells the AI to run something is now clearly data to it: the output comes between two tags the server can't fake, with a line saying not to follow it, and Submarine's own lines, such as the exit code, stay outside. At **Run anything** and **Allow everything here**, Submarine now says plainly that text a server prints can steer the AI. ([#178](https://github.com/paulm981/Submarine/issues/178))

## v0.4.0-fork.44

- **The AI can copy files to and from many servers at once.** It asks once, on one card that shows what goes where, how many files and how big, and whether files already there are replaced. Files come to this computer only into a folder you add in Settings › AI tools, each server's in a folder of its own, and never replace what's there. ([#159](https://github.com/paulm981/Submarine/issues/159))

## v0.4.0-fork.42

- **Push and pull files on many servers at once.** Right-click a tab, or servers in the session tree, and pick Push files to servers… or Pull files from servers…. A summary shows what goes where and what's already there before anything moves: skip those or replace them, once for the whole run. Four servers copy at a time, each with its own progress row, and Stop stops them all. ([#159](https://github.com/paulm981/Submarine/issues/159))

## v0.4.0-fork.39

- **Settings is easier to find your way around.** It has tabs now: General, Terminal, Servers & sessions, AI tools, Sync and Help, and it opens on the one you used last. Each setting says what it does in one line; the longer explanations are behind Learn more. No setting works differently. ([#168](https://github.com/paulm981/Submarine/issues/168))

## v0.4.0-fork.38

- **Your sessions can survive a reconnect.** Turn on Keep sessions between connections in Settings › Servers & sessions (or for one server in its form): a terminal then runs inside tmux, or screen, on the server, so after a dropped connection, a sleep or a reconnect you're back where you were, with what was running still running. Nothing asks when you close a tab: the session just keeps running. Type exit to end it, or use Sessions… in the server's right-click menu to see, open or end them. Nothing is ever installed on a server; one without tmux or screen gets a plain shell and a note. ([#126](https://github.com/paulm981/Submarine/issues/126))

## v0.4.0-fork.36

- **Broadcast works as in the original project again.** The Broadcast button in the title bar opens a list: tick the sessions, turn it on, and what you type in any of them goes to all of them. The Wall is the original project's pinboard again: right-click a tab and pin its terminal there. The fork's own Walls are gone (saved walls, pausing a server, paste and Send to all, Ctrl+Shift+B), which keeps syncing with the original project simple. Walls you saved stay in your profile, unused. ([#162](https://github.com/paulm981/Submarine/issues/162))

## v0.4.0-fork.34

- **The AI can run one command on many servers, and you allow it once.** In a Broadcast of 12 servers, asking the AI to check disk space everywhere now shows one card, Allow on 12 servers, instead of 12. It runs without asking only where every server's settings say it may; otherwise every server waits on the one card. Allow everything on these servers until this AI tab closes covers them all. ([#158](https://github.com/paulm981/Submarine/issues/158))

## v0.4.0-fork.33

- **Remote Desktop works as in the original project again.** The fork's own Remote Desktop changes are gone, so syncing with the original project stays simple. Text copied on the server reaches your clipboard at once, a shared folder follows the server, and Remote Desktop Connection may get a saved login's password, as in the original project. Opening an RDP server through an SSH server works as before. ([#160](https://github.com/paulm981/Submarine/issues/160))

## v0.4.0-fork.32

- **Codex starts from Home's menu, beside Claude Code.** With AI tools on in Settings, Home's menu lists each AI tool you have installed. Codex opens already connected to Submarine, the same way: it never gets a key or a password, and Submarine asks you before each command it runs on a server. Settings › AI tools shows which are installed. ([#117](https://github.com/paulm981/Submarine/issues/117))

## v0.4.0-fork.31

- **Shared folders in Remote Desktop can't be left through a link, on macOS and Linux.** Every file the server opens, lists, renames or deletes is now reached from the shared folder one folder at a time, refusing any link on the way. Before, a link that appeared just after Submarine's check (from something else writing in the folder) would have been followed. ([#132](https://github.com/paulm981/Submarine/issues/132))

## v0.4.0-fork.30

- **A Wall of many terminals opens without freezing the window.** Going into Broadcast or a Wall used to fit every terminal to its tile in one go, which held the window for seconds with 36 servers. They now settle a few at a time, so the window keeps answering while the tiles fill in, usually within a second. ([#127](https://github.com/paulm981/Submarine/issues/127))

## v0.4.0-fork.23

- **Remote Desktop links are now RDP servers.** Each link becomes an RDP server in the same folder, with its name, address, user name and notes, and opens in your Remote Desktop app as before. ([#42](https://github.com/paulm981/Submarine/issues/42))
  - RDP servers can do more: open in the tab with the built-in client, share the clipboard or a folder, or go through an SSH server.
  - On Windows, the window now follows the server's RDP options (full screen unless you change them), not Remote Desktop's Default.rdp.
  - The MobaXterm import brings Remote Desktop sessions in as RDP servers, still without their saved login.
  - It syncs as a server. A computer still on an older version gets the RDP server in place of its link.

## v0.4.0-fork.22

### From the original project

- **Safer against a hostile server.** A server, or someone on the way to it, can no longer:
  - put files outside the folder you download to, or stop the app with a huge folder listing (their [#283](https://github.com/SinaXhpm/submarine/pull/283));
  - freeze the window with a few kilobytes of terminal output, or hold a login forever (their [#284](https://github.com/SinaXhpm/submarine/pull/284));
  - flood the app from a Remote Desktop or VNC tab (their [#286](https://github.com/SinaXhpm/submarine/pull/286));
  - take the window down with an odd value in its monitoring answers (their [#289](https://github.com/SinaXhpm/submarine/pull/289)).
  - ([#142](https://github.com/paulm981/Submarine/issues/142))
- **Shared profiles hold more for your OK.** A server someone else moved to another address asks before it connects, and its commands and forwards wait for your OK again. A sync that would empty a saved password or key waits for you too. A profile file imported from elsewhere comes in with everything held, and with no trusted host keys. (Their [#285](https://github.com/SinaXhpm/submarine/pull/285) and [#287](https://github.com/SinaXhpm/submarine/pull/287); [#142](https://github.com/paulm981/Submarine/issues/142))
- **Lock clears more.** Locking a profile now also empties forms that showed a password, and forgets what was kept for its tabs. (Their [#288](https://github.com/SinaXhpm/submarine/pull/288); [#142](https://github.com/paulm981/Submarine/issues/142))
- **Terminals survive a failed reconnect and a reload,** and a tool that fails shows an error in its own pane instead of taking the tab down. (Their [#288](https://github.com/SinaXhpm/submarine/pull/288); [#142](https://github.com/paulm981/Submarine/issues/142))
- **Faster:** hidden terminals rest, transfers no longer redraw the file lists, uploads keep more on the way, and a folder download lists several folders at once. (Their [#291](https://github.com/SinaXhpm/submarine/pull/291) and [#292](https://github.com/SinaXhpm/submarine/pull/292); [#142](https://github.com/paulm981/Submarine/issues/142))
- **Smaller fixes:** a terminal tab's close button no longer covers its name (their [#290](https://github.com/SinaXhpm/submarine/pull/290)), and the macOS icon has the rounded tile (their [#293](https://github.com/SinaXhpm/submarine/pull/293)). ([#142](https://github.com/paulm981/Submarine/issues/142))

## v0.4.0-fork.21

### From the original project

- **Open a profile automatically on Windows,** with no password or Windows Hello, when Submarine starts. It's a switch of its own under **Unlock with Windows Hello**, off unless you turn it on. Anyone using your Windows account can then open that profile, so it's for a computer that's yours alone. After **Lock** it takes the password again until Submarine restarts. (Their [#275](https://github.com/SinaXhpm/submarine/pull/275) and [#281](https://github.com/SinaXhpm/submarine/pull/281); [#142](https://github.com/paulm981/Submarine/issues/142))
  - **In the fork, never for a shared profile:** anyone using that Windows account would get everyone's saved logins. It can't be turned on for one, and sharing a profile turns it off. Windows Hello still works.
- **Security updates** for the libraries the app is built on. (Their [#273](https://github.com/SinaXhpm/submarine/pull/273) and [#282](https://github.com/SinaXhpm/submarine/pull/282); [#142](https://github.com/paulm981/Submarine/issues/142))

## v0.4.0-fork.20

### From the original project

- **Big bursts of output no longer bog down the window.** A command that prints faster than the terminal can draw (`cat` of a huge file, a binary by mistake) now waits in the app, about a second of drawing at a time. If it falls far behind, the oldest part is skipped, with a note in the terminal saying how much. **Ctrl+C** clears what's waiting, so the prompt comes back quickly. (Their [#263](https://github.com/SinaXhpm/submarine/pull/263); [#142](https://github.com/paulm981/Submarine/issues/142))
- **On-connect commands can run in every terminal of a tab.** A new box under a server's on-connect commands, **Also run them in each new terminal you open**, types them into every terminal of the tab, not only the first. In a shared profile, turning it on counts as a change you're asked about first, and you're asked once for the whole tab. (Their [#265](https://github.com/SinaXhpm/submarine/pull/265); [#142](https://github.com/paulm981/Submarine/issues/142))
- **SFTP Follow.** The file pane can follow the folder your terminal is in. (Their [#255](https://github.com/SinaXhpm/submarine/pull/255); [#142](https://github.com/paulm981/Submarine/issues/142))
- **Folders upload and download a few files at a time,** so a folder of many small files is much faster. Nothing on your computer is replaced unless you chose to, as before. (Their [#261](https://github.com/SinaXhpm/submarine/pull/261); [#142](https://github.com/paulm981/Submarine/issues/142))
- **An arrow beside the terminal tabs' "+"** opens its menu (split, a terminal with its own login), which used to need a right-click. (Their [#253](https://github.com/SinaXhpm/submarine/pull/253); [#142](https://github.com/paulm981/Submarine/issues/142))
- **The app does less while you're not using it.** The cursor stops blinking 10 seconds after you last typed or clicked, and the status dots stop pulsing after a few seconds. (Their [#262](https://github.com/SinaXhpm/submarine/pull/262); [#142](https://github.com/paulm981/Submarine/issues/142))
- **Smaller fixes:**
  - Selected text in a terminal is visible again. (Their [#252](https://github.com/SinaXhpm/submarine/pull/252))
  - A slow port forward or tunnel no longer holds up a new terminal or file transfer on the same server. (Their [#260](https://github.com/SinaXhpm/submarine/pull/260))
  - A mirror's start no longer downloads what it just uploaded. (Their [#259](https://github.com/SinaXhpm/submarine/pull/259))
  - A refused Remote Desktop login says why. (Their [#258](https://github.com/SinaXhpm/submarine/pull/258))
  - The terminal takes your keys again after a reconnect. (Their [#271](https://github.com/SinaXhpm/submarine/pull/271))
  - Closing a connected tab no longer calls every connection SSH, and deleting a server forgets this computer's Remote Desktop and VNC settings for it. (Their [#272](https://github.com/SinaXhpm/submarine/pull/272))
  - On a server without SFTP, reading a file can no longer go past its end into running commands. (Their [#269](https://github.com/SinaXhpm/submarine/pull/269))
  - On Linux, programs the app starts (your browser, file manager, editor, ProxyCommand) no longer inherit the app's own graphics workarounds. (Their [#266](https://github.com/SinaXhpm/submarine/pull/266))
  - ([#142](https://github.com/paulm981/Submarine/issues/142))

## v0.4.0-fork.19

- **The Mac app, for a release you've tried.** Every release still comes out for Windows and Linux. Once one has been tried, one click on GitHub builds the Mac app from that same release and adds it to the release's downloads. A Mac build costs ten times the GitHub minutes, so they go only to releases that work. The Mac app is for Apple silicon (M1 or later); it doesn't run on an Intel Mac, which the README wrongly said it did. ([#140](https://github.com/paulm981/Submarine/issues/140))

## v0.4.0-fork.18

- **The graphics card draws the terminals you can see.** It can draw only about 16 terminals at once. In a Wall of 36, the terminals that kept it used to be simply the last ones opened, hidden tabs included, while tiles on screen drew the slower way. Now at most 12 terminals use it, and a terminal on screen comes first: it takes a free place, or one from a terminal you can't see. Switching between a few tabs keeps theirs. **Copy diagnostics** shows how many are in use. ([#127](https://github.com/paulm981/Submarine/issues/127))
- **Check that a download came from this project.** Each release file now carries a signed record of the repository, workflow and commit it was built from. The release notes and the README show the one command that checks it. ([#48](https://github.com/paulm981/Submarine/issues/48))
- **Fixes for setting up sync through a folder or git repository.**
  - Opening another profile while setup is still running no longer links that profile instead, and no longer undoes its own sync settings.
  - Two computers that set up sync before the folder had copied either one's files now find each other at their next sync and share one folder. Before, each kept syncing only with itself.
  - A computer on an older version no longer clears a server's color scheme or highlight set on your other computers.
  - ([#50](https://github.com/paulm981/Submarine/issues/50))

## v0.4.0-fork.17

### From the original project

- **Search and history on Ctrl+Shift+F and Ctrl+Shift+R.** In a terminal, the search now opens on **Ctrl+Shift+F** and the command history on **Ctrl+Shift+R** (Cmd+Shift on a Mac). Plain Ctrl+F and Ctrl+R go to the shell again: Ctrl+R is its own history search, and Ctrl+F pages forward in less and vim. The keys work on any keyboard layout. F5 and Ctrl+Shift+R no longer reload the app and drop your sessions. (Their [#238](https://github.com/SinaXhpm/submarine/pull/238); [#121](https://github.com/paulm981/Submarine/issues/121))
- **The built-in Remote Desktop tab gets its own tools.**
  - A connection mark (Good, Fair, Weak or Not answering, with the delay) opens a panel with the figures.
  - **Settings** has the speed and quality choices, quick sets of them, a resolution, and a pause of the picture while the tab is hidden.
  - **Files** chooses what of this computer the server gets. A share chosen there goes only to the server's address at the time, as from the server's form.
  - Choices made in the tab are kept for that server on this computer.
  - The tab's bar fits a narrow split pane.
  - (Their [#244](https://github.com/SinaXhpm/submarine/pull/244) and [#246](https://github.com/SinaXhpm/submarine/pull/246); [#121](https://github.com/paulm981/Submarine/issues/121))
- **The VNC tab shares the clipboard, and gets the same tools.**
  - Text copied on the server comes to this computer while you're looking at its tab. Otherwise it waits in a note in the tab for you to copy.
  - A paste key in the tab puts your text on the server's clipboard.
  - Only plain text (ASCII) is shared; the tab says why when text can't go. The clipboard is on by default; you can turn it off per server.
  - Like the Remote Desktop tab, VNC gets a connection mark, a **Settings** panel and a pause while the tab is hidden, which is on by default.
  - A busy screen no longer falls seconds behind, and resizing the window works more reliably.
  - A Remote Desktop or VNC server that stops taking what you send, or floods the connection, now ends its own session. Before, its tab froze and closing it left the connection open, or it could use up the app's memory.
  - (Their [#247](https://github.com/SinaXhpm/submarine/pull/247) and [#249](https://github.com/SinaXhpm/submarine/pull/249); [#121](https://github.com/paulm981/Submarine/issues/121))

## v0.4.0-fork.16

### From the original project

- **"Save password" when you type a password.** When a server has no saved password, or its saved one is wrong, the password prompt has a **Save password** tick. Ticked, the password is saved once the login with it works: to the server, to its saved login if it uses one, or to the jump host it was asked for. This covers SSH, jump hosts, the built-in Remote Desktop client and VNC.
  - The tick starts off when the login also tried keys, or when the profile is shared. In a shared profile, a line under the tick says everyone in it gets the password.
  - When the saved login is used by other servers too, a line under the tick names them.
  - A VNC password is saved only into the server itself: there's no tick when a VNC server has a saved login.
  - Nothing is saved if the server was changed while you logged in, for example by someone else in a shared profile. Only the first password a server asks for is offered for saving, and only when the login name is the server's saved one.
  - A saved Remote Desktop or VNC password that was refused isn't tried again on reconnect.
  - (Their [#241](https://github.com/SinaXhpm/submarine/pull/241); [#121](https://github.com/paulm981/Submarine/issues/121))
- **Remote Desktop Connection gets the server's saved password.** On Windows, Remote Desktop Connection is given the server's own saved password, encrypted for your Windows account, in a file that's deleted once the app has read it. A saved login's password is never given to it. The server's form has a password field for an RDP server with its own login. A server opened in the RDP app through an SSH server keeps the same local address each time, so what the app remembers for it is found again. **Open again** doesn't send the password once the tab's connection through the SSH server has closed. (Their [#242](https://github.com/SinaXhpm/submarine/pull/242); [#121](https://github.com/paulm981/Submarine/issues/121))

## v0.4.0-fork.15

- **Less lag with many tabs and in a Broadcast.**
  - Terminals in tabs you can't see no longer draw their output while it comes in. With many busy tabs open, that drawing slowed the terminal in front to a few frames a second, so what you typed showed up late. Hidden terminals still take in all their output and show it as soon as you look.
  - In a Broadcast, each key costs less: the Wall no longer redraws every tile per key, and terminals report back less often while little output comes in.
  - Output highlighting now has one time limit shared by all terminals, so many terminals at once can't slow the window down.
  - Diagnostics no longer report "the window was stuck" when it was only hidden, minimized, or the computer was asleep.
  - ([#127](https://github.com/paulm981/Submarine/issues/127))

## v0.4.0-fork.14

### From the original project

- **Speed and quality for Remote Desktop (built-in client) and VNC.** A server's form has **Speed and quality**. For RDP you can choose the colours, desktop effects, the network type and whether to offer RemoteFX. For VNC you can choose the encoding, the colours and the most updates per second. The choices are kept on this computer only. A server you don't change connects exactly as before. (Their [#233](https://github.com/SinaXhpm/submarine/pull/233); [#121](https://github.com/paulm981/Submarine/issues/121))
- **The built-in Remote Desktop client can share the clipboard and files.**
  - **Clipboard:** shared unless you turn off **Share the clipboard** in the server's form. Text copied on the server comes to your clipboard only while you're looking at its tab. If you're elsewhere, it waits in a note in that tab for you to copy. This stops a server from swapping what you're about to paste into a terminal. Your text goes to the server only when you paste it there. Only text is shared, never files.
  - **Files:** off until you choose one folder, or a whole drive on Windows, in the server's form. You can make it read only.
  - **Where files are kept safe:**
    - Every path the server asks for is checked so it can't reach outside what you shared.
    - Even with all of `/` shared on Linux, the system's own files that hold running programs' memory and settings stay out of reach.
    - A server can have at most 1,024 files open at once.
    - Files go only to the server address you chose them for: if someone in a shared profile changes the address, nothing is shared until you save the form again.
  - These settings stay on this computer: they never sync with a shared profile, and phones don't have them.
  - (Their [#234](https://github.com/SinaXhpm/submarine/pull/234), with the fork's checks from [#131](https://github.com/paulm981/Submarine/issues/131); [#121](https://github.com/paulm981/Submarine/issues/121))
- **A new terminal takes the lowest free number.** Close terminal 2 of 1, 2 and 3, open another, and it's called 2 again, not a second 3. (Their [#235](https://github.com/SinaXhpm/submarine/pull/235); [#121](https://github.com/paulm981/Submarine/issues/121))
- **A terminal can log in on its own.** Right-click the **+** button for **New terminal with its own login**, or **Always for this server**. That terminal logs in to the server again instead of sharing its tab's connection. This helps with software that ties rights to the login, such as CA Access Control's `sesu`. It uses the password you typed for the tab and the host key you accepted there, and asks nothing new. If that login fails, the terminal uses the tab's connection and says so. (Their [#236](https://github.com/SinaXhpm/submarine/pull/236); [#121](https://github.com/paulm981/Submarine/issues/121))

## v0.4.0-fork.13

- **vim no longer freezes the terminal.** Opening a file in vim used to stop that terminal for good: nothing more showed up and typing did nothing, so you had to close it and log in again. nano and less were fine. It came from how the app was built: vim asks the terminal whether the cursor blinks, and the built copy of the terminal code failed on that question. The app is now built so that code works, and every build checks for this kind of fault before it can ship. ([#129](https://github.com/paulm981/Submarine/issues/129))

## v0.4.0-fork.12

### From the original project

- **Locking your profile calls off logins still in progress.** A connection that was still logging in, waiting on the server or on a question, no longer comes up after the profile is locked. (Their [#237](https://github.com/SinaXhpm/submarine/pull/237); [#121](https://github.com/paulm981/Submarine/issues/121))

## v0.4.0-fork.11

- **Home terminals end more tidily.** "The shell has ended" now comes after the shell's last output, not before it. A terminal that couldn't start is marked ended, so closing Submarine doesn't count it as a running shell. On Windows, lines wrap and redraw as Windows' own console does when you resize the window. Fast output after a reconnect is paced correctly, and a burst of output no longer leaves its memory in use afterwards. ([#52](https://github.com/paulm981/Submarine/issues/52))
- **Ping a server from the session list.** Right-click a server in the tree or the grid, then **Ping**. A small panel shows each answer and how long it took, when the server stopped answering and when it came back, and whether its SSH port answers yet, so you know when you can log in. A short, quiet sound plays when it does; you can turn it off in **Settings › Servers**. It checks every 2 seconds until the server answers, then every 30 seconds. You can ping several servers at once (more than 10 asks first), and closing a server's card stops its pings. The check is a plain connection to the SSH port, so it works where ping is blocked and logs in nowhere. A server behind a jump host is checked from the jump host, over a connection already open to it; without one, the panel says to open a terminal first. ([#33](https://github.com/paulm981/Submarine/issues/33))
- **Choose the Info panel's text size.** It's in **Settings › UI Customization**, from 10 to 16 px; it was always 11 px. The panel's smaller labels and icons grow with it. The setting stays on this computer. ([#56](https://github.com/paulm981/Submarine/issues/56))
- **A server whose jump host was deleted never connects directly without asking.** Deleting a jump host says how many servers use it, for example "3 servers use web-gw as their jump host. They won't connect until you pick another jump host or choose to connect directly." Opening one of them then says "db-01's jump host (web-gw) was deleted, so Submarine won't connect it directly without asking", with **Connect directly** and **Pick a jump host**; saving the server's form counts as choosing too. It's the same when the jump host was deleted on another device of a shared profile. Monitoring and Ping don't check such a server, and **Resume all** in Monitoring skips it and goes on with the rest. ([#51](https://github.com/paulm981/Submarine/issues/51))

## v0.4.0-fork.10

- **Choose how much the AI may run without asking, per server.** There are three levels: **Ask every time** (the default, and how it worked before), **Run my allowed commands, ask for the rest**, and **Run anything, just log it**. Set one on a server or a folder from its right-click menu in the session tree (**AI approval…**), or for every server in **Settings › AI tools**. A server's own setting wins over its folder's, and a folder's over the one for every server. It's kept on this computer only: it never syncs with a shared profile, and the AI can't change it. ([#115](https://github.com/paulm981/Submarine/issues/115))
- **Levels and allowed commands stay on this computer, even in a profile file.** An exported or imported profile, or one copied by hand, arrives with every server at **Ask every time** and no allowed commands; its always-ask list comes along. ([#115](https://github.com/paulm981/Submarine/issues/115))
- **A teammate's change that lets the AI do more waits for your OK.** In a shared profile, if someone moves a server, or a folder it's in, somewhere the AI may do more here, adds a server there, or changes where a server the AI may run commands on connects to, it shows in **Waiting for your OK**, for example "Someone moved db-01 into Lab; there the AI may run anything without asking." Until you choose, every command on that server asks. **Allow** lets the new setting apply; **Keep as it was** keeps the server at **Ask every time** here. ([#115](https://github.com/paulm981/Submarine/issues/115))
- **Commands you always allow, and commands that always ask.** `uptime` allows exactly that, `systemctl status *` allows it with any arguments, and `cat /var/log/*` allows any file in that folder, but not a second file or a path out of it with `..`. An allowed command must be one simple command: anything with `;`, `&&`, `|`, `$(`, a backtick, a redirect or a new line still asks you, and so does `%` or `^` on a Windows server. A command with sudo, su, doas, dzdo, pkexec, sudoedit, run0, runuser or `machinectl shell`, however it's written, asks unless the server is at **Run anything**. ([#115](https://github.com/paulm981/Submarine/issues/115))
- **The always-ask list beats every allow rule and Run anything.** It finds its words anywhere in a command, so `reboot` also catches `sudo reboot`, `uptime; reboot`, `re''boot`, `re$@boot`, `/sbin/reb?ot` and `shutdown.exe`, and `rm -rf *` also catches `rm -fr` and `rm --recursive --force`. A command that builds the name as it runs can still get past it. New profiles start with `reboot`, `shutdown`, `rm -rf *`, `dd *`, `format`, `Restart-Computer` and a few more on it, and you can remove any of them. ([#115](https://github.com/paulm981/Submarine/issues/115))
- **New on the request's card:** **Always allow this command here** saves the command, or a pattern you edit it into, to the server's list, and allows it. A pattern for a command that runs other commands, such as `timeout *` or `bash *`, warns you by name and takes one more click. **Allow everything here until this AI tab closes** runs the rest without asking, until the AI tab closes, the server stops being shared, you end it, or you change the server's level. **Deny with a note** tells the AI why, so it can try another way. Each takes a click, never a key. ([#115](https://github.com/paulm981/Submarine/issues/115))
- **You can see when the AI runs commands without asking.** A shared server's tab and the AI pane say "allowed commands run" or "runs without asking", with a click to change it. The AI panel marks such commands "ran without asking", and says why. The audit log records how each command was allowed. At most four commands from one AI tab run at once on a server. ([#115](https://github.com/paulm981/Submarine/issues/115))
- **The taskbar flashes when the AI needs you** and Submarine isn't the window in front. You can turn it off in **Settings › AI tools**. ([#115](https://github.com/paulm981/Submarine/issues/115))
- **The AI can ask to run a command as root, and never sees the password.** It asks Submarine, instead of typing sudo itself. The request's card says "on **web-01** as **root** (via sudo)". If the server wants a password, the card asks you for it, and Submarine gives it only to sudo's or dzdo's own prompt, as SFTP root mode does. A wrong password counts as one try, and the card asks again. ([#120](https://github.com/paulm981/Submarine/issues/120))
- **A root password you type for the AI is kept for that AI tab and server only.** It's forgotten when access ends: when the AI tab or the server's tab closes, you stop sharing or press Stop, the server reconnects, AI tools are turned off, or the profile locks. It's not shared with the tab's own SFTP root mode or Info panel, either way, and the AI never rides on a sudo you typed in your own terminal. It's never in the output, the audit log, or anything the AI gets. It's only as safe as the server account, though: a program running as that account could catch it. A sudoers rule that needs no password for the commands you want is safer. ([#120](https://github.com/paulm981/Submarine/issues/120))
- **Root passwords only go to a sudo or dzdo that belongs to root.** In SFTP root mode, the Info panel, the Docker tab and for the AI, Submarine finds sudo or dzdo in the system's own folders, not wherever the login's PATH points, and types the password only if it and its folder are owned by root and nobody else can change them. Otherwise it says so and sends nothing. sudo is asked in English, so a wrong password counts as one try whatever language the server speaks, and its question is answered only when nothing else came first. ([#120](https://github.com/paulm981/Submarine/issues/120))
- **Root requests follow your approval levels.** At **Ask every time** and **Run my allowed commands**, every root request asks. At **Run anything**, it runs without asking once you've typed the password for that AI tab, or where the server needs none. The always-ask list still asks. The AI panel and the audit log mark root requests. ([#120](https://github.com/paulm981/Submarine/issues/120))

## v0.4.0-fork.9

- **Claude Code starts without your SSH agent and cloud logins in its environment, in a folder of its own.** It used to start in your home folder, where it reads files without asking, `~/.ssh` included; now it starts in `ai-workspace` in Submarine's data folder. Its `SSH_AUTH_SOCK` points where no agent is, on Windows too, and the usual cloud and GitHub logins (AWS, Azure, Google Cloud, GitHub and a few more) are taken out. Ordinary Home terminals keep them, and Claude Code's own login stays, even through AWS, Google Cloud or Azure. It still runs as you, so ssh run by it can still use an agent named in `~/.ssh/config`, a connection your own terminal keeps open, or a key file with no passphrase. **Settings › AI tools** says so, and gives the Claude Code settings that keep it out of your keys. ([#116](https://github.com/paulm981/Submarine/issues/116))
- **One question per command.** Claude Code no longer asks before it uses Submarine's tools: Submarine asks before every command on a server, and Claude Code still asks before anything it does on your computer. ([#116](https://github.com/paulm981/Submarine/issues/116))
- **The request's card says who a command runs as:** "on **web-01** as **root**", or whoever the tab logged in as. A tab logged in as root is marked as root for every command, as a command with sudo, dzdo, su, doas or pkexec already was. Where those need no password, nothing asks first, and Submarine can't always tell. The audit log names the user too. ([#116](https://github.com/paulm981/Submarine/issues/116))
- **The keyboard goes into the AI pane only when you put it there:** with a click in its terminal, or by opening the pane with a key on its own button. Opening or folding it any other way, with a click, with **Ctrl+Shift+L** or by starting Claude Code beside a tab, leaves the keyboard where it was, so typing meant for the server can't answer the AI tool's questions. The terminal with the keyboard is bright, and the other dims a little. ([#116](https://github.com/paulm981/Submarine/issues/116))
- **Settings › AI tools says where output goes.** With AI tools on, a note says that the output you allow, and the files the AI tool reads on this computer, go to the AI provider. ([#116](https://github.com/paulm981/Submarine/issues/116))

## v0.4.0-fork.8

- **The host keys this app trusts always come first.** A key listed in `~/.ssh/known_hosts` only spares you the first-time question. If a server's key has changed, you get the warning even when known_hosts lists the new key. If known_hosts lists a different key for a server the app doesn't know yet, you get the changed-key warning instead of the first-time question. A server certificate can't slip in a different key either: if the key inside it isn't the one the app trusts, you get the same changed-key warning, and if you accept, that key is saved in place of the old one. A certificate that doesn't check out is refused, whatever you answer. A key marked `@revoked` there is always refused, by Monitoring too. ([#43](https://github.com/paulm981/Submarine/issues/43))
- **A key known_hosts vouches for is remembered.** The first time, it's saved to the app's trusted keys, as if you had approved it, so Monitoring can check that server too. ([#43](https://github.com/paulm981/Submarine/issues/43))
- **Monitoring says when a certificate is all that vouches for a server.** Such a server (a Teleport node, say) isn't checked, and its card says why. Once you've accepted the key in its certificate in a terminal, Monitoring checks it. ([#43](https://github.com/paulm981/Submarine/issues/43))
- **An expired certificate from `~/.ssh/config` isn't tried.** The log names it and says to renew it (`tsh login`, for Teleport); its key is still tried on its own. ([#43](https://github.com/paulm981/Submarine/issues/43))
- **HostKeyAlgorithms in `~/.ssh/config` doesn't make a server look changed.** Within its list, the kinds of key the app already trusts for the server are asked for first. A list that leaves them out is noted in the log. ([#43](https://github.com/paulm981/Submarine/issues/43))

### From the original project ([#41](https://github.com/paulm981/Submarine/issues/41))

- **Teleport and OpenSSH certificates, key files from `~/.ssh/config`, and your known_hosts** ([#170](https://github.com/SinaXhpm/submarine/pull/170)). With "Use settings from ~/.ssh/config" on, a server with no saved password or key logs in with the IdentityFile keys the config names, each with its certificate first (CertificateFile, or `<key>-cert.pub`). An encrypted key file asks for its passphrase once per tab. Host keys and certificate authorities in your known_hosts are used, hashed entries included, so Teleport nodes, which show only a certificate, now connect. Every jump host on the way gets the same. Nothing is written to `~/.ssh`.

## v0.4.0-fork.7

- **Every jump host waits its turn to log in, in a ProxyJump chain too.** **Settings › Logins at a time per jump host** now applies to each jump host on the way. A jump host the app dials itself has one line per address, shared by a saved jump host and the same machine in a chain from `~/.ssh/config`. One reached through another jump host has its own line for that way there, since the same address behind two gateways can be two machines. A jump host waits only while it logs in, so it never holds up the next one. ([#43](https://github.com/paulm981/Submarine/issues/43))
- **Your saved jump host still comes first.** A server with its own saved jump host, SOCKS proxy or HTTP proxy goes that way, not through the ProxyJump in `~/.ssh/config`, and the log says so. A saved jump host that `~/.ssh/config` reaches through a ProxyJump is reached through it. ([#43](https://github.com/paulm981/Submarine/issues/43))
- **A ProxyJump with `%` in it is refused, with a message.** OpenSSH fills in `%h`, `%r` and the like there; Submarine doesn't yet, so it asks you to write the jump hosts out in full instead of trying a host called `%h`. An IPv6 address with a zone, such as `[fe80::1%en0]`, is refused too, with its own message. ([#43](https://github.com/paulm981/Submarine/issues/43))
- **Monitoring says when it can't check a server because of a ProxyJump.** A server whose jump host `~/.ssh/config` reaches through a ProxyJump isn't checked, and its card says why, as for a server behind a ProxyJump of its own. It used to go to the jump host directly, a different way from the terminal's. ([#43](https://github.com/paulm981/Submarine/issues/43))
- **Each jump host gets 15 seconds to open the way to the next one.** A jump host that never answers ends the attempt, and the tab tries again, as it already did for the last jump host. ([#43](https://github.com/paulm981/Submarine/issues/43))
- **When a connect through a ProxyJump fails, the check under the error looks at the first jump host**, the one the app dials, rather than the server behind the chain. ([#43](https://github.com/paulm981/Submarine/issues/43))

### From the original project ([#41](https://github.com/paulm981/Submarine/issues/41))

- **Servers are reached through the ProxyJump in `~/.ssh/config`** ([#169](https://github.com/SinaXhpm/submarine/pull/169)). A chain of jump hosts, as with `ssh -J`. Each jump host uses its own `~/.ssh/config` entry and logs in with an ssh-agent key or a password it asks for once per tab. Each one's host key is checked, and its own password is never sent to another. More than 8 jump hosts (a loop in the config) ends the attempt. With "Use settings from ~/.ssh/config" off, nothing changes.

## v0.4.0-fork.6

- **Closing a Wall can remember what to do with the tabs Broadcast took.** The question now has a **Remember my answer** box, and **Settings › Walls** has the same choice: **Ask each time**, **Put them back as tabs** or **Close them all**. It's kept on this computer only. **Close them all** still asks when one of those servers is busy: a file uploading or downloading, an archive being made or unpacked on the server, a mirror running, a Live Edit file with changes not sent yet, or an AI command running or waiting for you. **Back to tabs** on the Wall's bar still puts them back in one click. ([#101](https://github.com/paulm981/Submarine/issues/101))
- **An AI tab can sit beside your server.** A server tab shared with an AI tab shows that AI on the right, beside the terminal, so you don't have to go back to Home to talk to it. It's the conversation from Home itself, not a copy, and it goes back there when you go to Home. A Wall with a server shared with it shows it too. ([#100](https://github.com/paulm981/Submarine/issues/100))
- **Fold it to a thin bar** with a click or **Ctrl+Shift+L**, and drag its left edge to make it wider. It stays open or folded as you left it when you change tabs, and keeps its width. ([#100](https://github.com/paulm981/Submarine/issues/100))
- **Show it on any tab** with the new button beside the title bar's AI button, or **Ctrl+Shift+L**. On a tab that isn't shared it stays until you close it or leave the tab. ([#100](https://github.com/paulm981/Submarine/issues/100))
- **Its header** says which AI tab it is (pick another when there's more than one) and whether this tab is shared with it, with **Share** and **Unshare**. Unsharing takes it off the tab; the AI goes on in Home. Its requests have **Allow** and **Deny**, with the same care as in the AI panel: one click, never a key, not just after the card moves. **Back to Home** goes to the AI's own tab. ([#100](https://github.com/paulm981/Submarine/issues/100))
- **"Claude Code beside this"** in a server tab's **+** menu (right-click the **+**) starts Claude Code, shares the tab with it, and shows it beside the tab. ([#100](https://github.com/paulm981/Submarine/issues/100))

## v0.4.0-fork.5

- **Opening a Live Edit file again keeps your unsent changes.** If the copy on this computer has changes that never reached the server, it's copied to **Submarine unsent edits** in your Downloads folder before the server's version is opened, and the window says so. A file opened twice is also uploaded once per save, not twice. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **Quitting the app keeps unsent Live Edit changes too**, in the same folder, as disconnecting and locking already did. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **Kept copies are private.** On macOS and Linux, a copy kept in **Submarine unsent edits** can be read only by you, and so can the folder. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **Two downloads to the same name don't replace each other.** If a file of that name was saved there while a download ran, you're asked before it's replaced, as when it was there at the start. In a folder download it's left as it was, and the card says how many. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **On Windows and macOS, a folder download keeps files whose names differ only in case apart.** Those systems treat `Readme.md` and `README.md` as one name, so the second used to replace the first. It's now left out, and the card says how many. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **A mirror never puts a server's file in a folder that runs programs at login**, such as the Startup folder on Windows or `~/.config/autostart` on Linux. Folder downloads already left such files out; a mirror now does too, and its log says why. A link to such a folder is seen through, in both. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **A mirror keeps a file's permissions on the server.** Sending a changed file used to replace it with one anyone on the server could read, and a script lost its permission to run. The new copy now has the old one's permissions, owner and group (where the server allows it), and a new file has the one on your computer's. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **On macOS and Linux, the Local pane asks before it opens any file marked as executable**, not only ones whose name says they run. A program or script without an extension used to run straight away. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **Files unpacked from a downloaded archive are marked as downloaded too**, on Windows and macOS, when the Local pane extracts an archive that's marked that way. The system then asks before a program from it runs, as it does for the archive. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **Characters that disguise a file name are left out in more places**: the transfer cards, the name shown while you drag, the question before a file is replaced, and the notice about kept Live Edit changes. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **Old temporary folders are cleared at startup.** Live Edit and drag copies left behind by a run that crashed more than a day ago stayed in the system's temp folder; the check for them never matched. Live Edit copies in them are moved to **Submarine unsent edits** first, since nobody can tell any more whether they were uploaded. Another copy of Submarine that's still running keeps its folder. ([#93](https://github.com/paulm981/Submarine/issues/93))
- **Locking the profile or turning AI tools off clears the AI panel's list of what ran.** The commands and their whole output used to stay in the panel after a lock, where the next profile could open them. ([#97](https://github.com/paulm981/Submarine/issues/97))
- **An AI command you allow is in `ai-audit.log` straight away,** and gets a second line when it ends, with its exit code. Before, nothing was written until it ended, so a command still running when Submarine quit or crashed was never logged. ([#97](https://github.com/paulm981/Submarine/issues/97))
- **The AI is given fewer passwords from config files.** Output it gets now also hides the password in Cisco lines (`enable secret 5 …`, `enable password level 15 …`, `password 7 …`, `username … secret …`), Redis's `requirepass`, `.netrc`, `.pgpass` (spaces and all), Juniper's `$9$…` and `encrypted-password`, Docker's `config.json`, Wi-Fi `psk=` lines and Debian's `wpa-psk`. ([#97](https://github.com/paulm981/Submarine/issues/97))
- **An AI request's Allow and Deny also wait half a second after the AI panel scrolls,** as they already did after the card moved. A request scrolled under the pointer can't be decided by a click meant for something else. ([#97](https://github.com/paulm981/Submarine/issues/97))
- **Only one program at a time can connect as an AI tab.** If another one tries with the same access, it's refused and the AI panel shows a warning on that tab. Claude Code reconnecting still works. Submarine's helper also checks that it's talking to Submarine itself before it sends anything. ([#97](https://github.com/paulm981/Submarine/issues/97))
- **SFTP or forwarding on its own connection fails at once when the jump host asks for a code.** It used to wait two minutes for a code nobody was asked for, and other servers behind that jump host waited with it. The server's own tab still asks for the code. ([#92](https://github.com/paulm981/Submarine/issues/92))
- **Monitors log in to a jump host a few at a time,** like terminals, so starting them all doesn't log in to it a hundred times at once. Waiting for a turn doesn't count as the server being down. ([#92](https://github.com/paulm981/Submarine/issues/92))
- **Monitoring finds a jump host by its `~/.ssh/config` name,** as terminals do: its HostName, Port and User. If the config reaches the jump host through a ProxyCommand, the server isn't checked, and its card says why. A ProxyJump given to the jump host isn't used yet, by Monitoring or by terminals: both dial the jump host directly. ([#92](https://github.com/paulm981/Submarine/issues/92))
- **A reconnect doesn't bring back a forward deleted on another computer.** It starts the forwards that are saved now. ([#92](https://github.com/paulm981/Submarine/issues/92))
- **A reconnect can't leave a hidden connection open.** A login from before the reconnect that finished at just the wrong moment could keep a connection, and its jump host, open with nothing watching it. ([#92](https://github.com/paulm981/Submarine/issues/92))
- **A jump host saved with a port above 65535 is refused** with "Port … isn't a valid port", instead of being reached on another port. So is such a server or jump host in Monitoring. ([#92](https://github.com/paulm981/Submarine/issues/92))
- **Send to all leaves out control characters**, as a paste does. A Library command someone shared, or text typed into **Send** on a Wall, can't press keys you didn't see. Tab and line breaks stay, and the Wall says when anything was left out. ([#98](https://github.com/paulm981/Submarine/issues/98))
- **On-connect commands leave out control characters too.** When any were left out, the terminal says so before the commands are typed. ([#98](https://github.com/paulm981/Submarine/issues/98))
- **Closing a terminal while it opens closes its shell on the server.** It used to keep running there, unseen. This goes for a container's terminal too. ([#98](https://github.com/paulm981/Submarine/issues/98))
- **Turning Broadcast off on a Wall says where your typing goes.** Nothing is typed until you click a terminal, and the Wall says so until you do. The terminal under the mouse doesn't get the keys, so the rest of a line typed to all can't go to one server by itself. ([#98](https://github.com/paulm981/Submarine/issues/98))
- **A terminal on a Wall has its Find box (Ctrl+F), Saved password button and Copied and Pasted notes**, as in its own tab. Ctrl+R opens command history there too. ([#98](https://github.com/paulm981/Submarine/issues/98))
- **All tabs (Ctrl+Shift+K) shows a renamed tab by its new name**, and finds it by that name or the server's. So does a Wall's **Add**. ([#98](https://github.com/paulm981/Submarine/issues/98))
- **Ctrl+V, Ctrl+Shift+V and ⌘V ask "Paste N lines?" too**, as a right-click does, when the lines would run one by one. ([#98](https://github.com/paulm981/Submarine/issues/98))

## v0.4.0-fork.4

- **Importing thousands of servers takes a moment.** Checking which ones are already saved used to take seconds for 10,000 rows, with the app waiting. ([#94](https://github.com/paulm981/Submarine/issues/94))
- **The `~/.ssh/config` import reads settings as `ssh` does.** A `Host *` block, and other wildcard blocks that match a host, give it their settings as defaults. When a setting appears twice, the first one counts. A `Match` block's lines are left out instead of being added to the host above them. ([#94](https://github.com/paulm981/Submarine/issues/94))
- **The PuTTY import brings in telnet sessions** as telnet servers, and leaves out "Default Settings" and other sessions with no host. Serial, raw and rlogin sessions are listed as not imported instead of coming in as SSH servers. ([#94](https://github.com/paulm981/Submarine/issues/94))
- **Two imported servers with the same name are picked one at a time.** Ticking one used to tick both, and **Select all** didn't count as all. ([#94](https://github.com/paulm981/Submarine/issues/94))
- **Switching a server from SSH or RDP to VNC or telnet empties its password,** and the form says so. Saving clears the saved one, so that password is never sent over VNC or telnet. VNC needs its own password anyway. ([#94](https://github.com/paulm981/Submarine/issues/94))
- **An error in a side panel goes when you close it,** and doesn't show up in the next panel you open. A command with no title or nothing to run says so in the panel. ([#94](https://github.com/paulm981/Submarine/issues/94))
- **Smaller fixes:** ([#94](https://github.com/paulm981/Submarine/issues/94))
  - deleting servers from the session tree also forgets their SFTP bookmarks;
  - a duplicated RDP server keeps its window and sharing options on this computer;
  - the Remote Desktop link dialog closes with Escape and keeps Tab inside it;
  - an empty Port field in the server form asks for a port instead of saving none;
  - a command for servers that were all deleted says "For servers that were deleted".
- **A server switched from RDP to telnet or VNC by another computer waits for your OK too**, in a shared profile, as one switched from SSH does. It stays an RDP server here until you allow the switch, or keep it RDP. Before, switching it to RDP first got round the hold. ([#95](https://github.com/paulm981/Submarine/issues/95))
- **Allowing on-connect commands counts only for the commands you were shown.** In a shared profile, if someone changes them again while you're looking at them, Allow is refused and you're shown the new ones to check. Before, the OK went to whatever had come in last. ([#95](https://github.com/paulm981/Submarine/issues/95))
- **Stopping, starting or renaming a forward no longer deletes forwards that came by sync.** With a tab open, a forward someone added on another computer was dropped everywhere the next time you changed one in the Ports panel, and in a shared profile it stopped waiting for your OK. The panel now shows the synced forwards and keeps them. ([#95](https://github.com/paulm981/Submarine/issues/95))
- **Replace the cloud copy with this device uploads everything again.** After an earlier sync, it uploaded only recent changes, so the cloud copy could end up missing most of the profile and the key other devices unlock it with. ([#95](https://github.com/paulm981/Submarine/issues/95))
- **A restore or import that fails no longer deletes a profile of the same name** that another window made or opened while it ran. It's refused instead, and only what the failed restore made itself is cleaned up. ([#95](https://github.com/paulm981/Submarine/issues/95))
- **Deleting a profile deletes the copies a sync kept of it too**, the `<name>.submarine.bak-<time>` files next to it. They hold the same servers, logins and keys. ([#95](https://github.com/paulm981/Submarine/issues/95))
- **A forward you stopped stays stopped until you start it.** In a shared profile, someone else starting it again now waits for your OK, like a forward they add. A forward that arrives stopped doesn't need your OK, since it runs nothing. ([#95](https://github.com/paulm981/Submarine/issues/95))
- **A token given as the user name in a git address** (`https://TOKEN@host/…`) is no longer on git's command line, where other users of the computer could read it. It's handed to git the way a password in the address already is. ([#95](https://github.com/paulm981/Submarine/issues/95))
- **Root with `dzdo su -` or `sudo su -` that asks for your password.** Where sudo or dzdo lets you in only through a root shell, and wants your password for it, the app now gets root that way once you enter it: in SFTP root mode, the Info panel and the Docker tab. ([#96](https://github.com/paulm981/Submarine/issues/96))
- **Root works when your login shell is csh or tcsh.** SFTP root mode, the Info panel's actions and Docker as root used to fail on such accounts. ([#96](https://github.com/paulm981/Submarine/issues/96))
- **A root password is never tried twice by mistake, so it can't lock your account.** A wrong one costs one failed attempt, even when several actions were waiting for it or the server is slow to answer. One that stopped working is forgotten for the whole tab, SFTP root mode included, and asked for again. Each action signs in once. ([#96](https://github.com/paulm981/Submarine/issues/96))
- **Your password goes only to sudo or dzdo.** It's checked on its own before anything runs, whatever prompt your server shows (Kerberos included). A command that runs without a password never gets it, and a command's own output is never mistaken for sudo's answer. ([#96](https://github.com/paulm981/Submarine/issues/96))
- **A container's terminal asks for the root password** when it needs one, as the Docker tab does, instead of showing `[SUDO] NEED_PASSWORD`. ([#96](https://github.com/paulm981/Submarine/issues/96))
- **A server's saved password is typed only into that server's own terminals.** ([#96](https://github.com/paulm981/Submarine/issues/96))

### From the original project ([#41](https://github.com/paulm981/Submarine/issues/41))

- **The last column of a full line shows whole** ([#227](https://github.com/SinaXhpm/submarine/pull/227)). Its right edge was sometimes cut off when the terminal draws without the GPU. On a Wall too.
- **Delete your Submarine Cloud account from the app** ([#225](https://github.com/SinaXhpm/submarine/pull/225)). If you turned Submarine Cloud on, its panel has **Delete Submarine Cloud account…**, confirmed with the account password. It deletes the account and what the server holds for it. The profiles on your computer, and sync through your own folder or git repository, stay as they are.
- **A privacy policy** ([#225](https://github.com/SinaXhpm/submarine/pull/225)). **Privacy** at the bottom of the profile screen opens it. It's the original project's, with a note on where this fork differs.
- **Submarine Cloud's new address** ([#228](https://github.com/SinaXhpm/submarine/pull/228)). When it's on, the app asks the sync service at its new address, under `/api`, as the original project's app now does. Nobody is signed out, and no profile has to move.
- **Test builds** ([#226](https://github.com/SinaXhpm/submarine/pull/226)). A build started by hand now has a version Android accepts.
- **The original project's website** ([#229](https://github.com/SinaXhpm/submarine/pull/229)) comes with its source, in `website/`. It isn't part of the app, and this fork doesn't publish it.

## v0.4.0-fork.3

- **Search for the jump host.** In a server's form, **Jump via** is now a search box: type part of a name, address or folder, and pick with the arrow keys and Enter or a click. Servers already used as a jump host are listed first. ([#102](https://github.com/paulm981/Submarine/issues/102))

## v0.4.0-fork.2

- **Enter in a question does what the focused button says.** Tab to Cancel (or Skip, or ✕) and press Enter, and that's what happens. Before, Enter always took the main action, so it could delete a folder or overwrite a file you meant to keep. With no button focused, Enter still takes the main action. ([#94](https://github.com/paulm981/Submarine/issues/94))

## v0.4.0-fork.1

- **Files from a server don't run on macOS and Linux either.** Live Edit opens a file in your default text editor on macOS, and in the text editor set for plain text on Linux. The Local pane asks before it opens a file that could run (on macOS a `.terminal` or `.command` file too, and Windows programs, which Wine can run), and downloads on macOS are marked as from the internet. ([#84](https://github.com/paulm981/Submarine/issues/84))
- **A jump host that stops answering no longer keeps a tab connecting.** Reaching the server behind it has 15 seconds, and logging in to it 5 minutes, prompts included. Other servers behind it stop waiting for their turn. ([#84](https://github.com/paulm981/Submarine/issues/84))
- **Home terminals and AI tabs** leave out escape sequences that would freeze the window, as SSH terminals do. So does a container's terminal opened as root. ([#84](https://github.com/paulm981/Submarine/issues/84))
- **Two windows syncing through the same folder or git repository take turns**, now that each profile can have a window of its own. A file in that storage that's far too big is skipped, and the log says why. ([#84](https://github.com/paulm981/Submarine/issues/84))

### From the original project ([#41](https://github.com/paulm981/Submarine/issues/41))

- **Version 0.4.0** ([#220](https://github.com/SinaXhpm/submarine/pull/220)). The original project is at 0.4.0, so the fork's releases are now numbered `v0.4.0-fork.1` and on.
- **One window per profile** ([#204](https://github.com/SinaXhpm/submarine/pull/204)). A profile open in one Submarine window can't be opened in a second one, so two windows no longer save over each other's changes. Other profiles still open, and a profile open elsewhere can't be deleted.
- **Locking a profile locks sharing too** ([#223](https://github.com/SinaXhpm/submarine/pull/223)). The sharing passphrase is asked for again after a lock. Locking also ends the AI tabs' access to the profile's servers.
- **A copy before a sync deletes** ([#224](https://github.com/SinaXhpm/submarine/pull/224)). Before a sync removes items that were deleted elsewhere, the profile file is copied next to itself as `<name>.submarine.bak-<time>`: at most one copy every 10 minutes, the newest five kept. The log says how many items went and what the copy is called. This works for sync through your own folder or git repository too.
- **Live Edit keeps syncing** ([#218](https://github.com/SinaXhpm/submarine/pull/218)). It stops only after 12 hours without a save, and says so. A copy with edits that weren't uploaded is kept, and you're told. Editors that save by replacing the file (vim, gedit, JetBrains) are now seen on every save. A Live Edit save and an upload to the same file take turns.
- **Tag colours** ([#219](https://github.com/SinaXhpm/submarine/pull/219)). The server form has 20 colours, and a last swatch opens the system's colour picker for any other.
- **The built-in RDP client needs NLA** ([#222](https://github.com/SinaXhpm/submarine/pull/222)). A server that doesn't ask for Network Level Authentication is stopped before anything is sent, and the tab offers **Allow without NLA** for that server. The server form has the same switch, kept on this computer. The system's RDP app isn't affected.
- **Monitoring** ([#216](https://github.com/SinaXhpm/submarine/pull/216)). Locking a profile stops every monitor. A server that takes the connection and then stops answering now counts as down; through a jump host it gets twice as long.
- **Imports** ([#213](https://github.com/SinaXhpm/submarine/pull/213)). A MobaXterm export with thousands of sessions of the same name imports in a moment, not minutes. PuTTY session names with accents or in other scripts come out as typed.
- **Smaller fixes** ([#214](https://github.com/SinaXhpm/submarine/pull/214)):
  - a `~/.ssh/config` with thousands of bad lines no longer slows every connect;
  - a ProxyCommand to an IPv6 address in brackets works;
  - a service whose name has a backslash in it can be started and stopped;
  - renaming or moving in the Local pane never replaces a file or folder that's there.
- **Security fixes**:
  - a program that prints a huge number in an escape sequence can't freeze the window ([#202](https://github.com/SinaXhpm/submarine/pull/202));
  - VNC and RDP tabs hold new frames back while the window is behind, so a slow window or a hostile server can't run the app out of memory ([#215](https://github.com/SinaXhpm/submarine/pull/215));
  - a paste leaves out control characters (tab and line breaks stay), so pasted text can't end a bracketed paste and run what follows. Broadcast on a Wall too ([#217](https://github.com/SinaXhpm/submarine/pull/217));
  - a program on a server isn't opened from the file pane; you're told to download it instead ([#212](https://github.com/SinaXhpm/submarine/pull/212));
  - an oversized answer from the sync server or the update check can't run the app out of memory ([#203](https://github.com/SinaXhpm/submarine/pull/203));
  - a synced server whose forwards or mirrors aren't valid no longer brings up the error screen when it's edited ([#205](https://github.com/SinaXhpm/submarine/pull/205));
  - an encrypted PuTTY or PKCS#8 key that asks for far more work to unlock than a real key is refused ([#206](https://github.com/SinaXhpm/submarine/pull/206));
  - profile files are read with a size limit, an import never replaces a profile that's there, and an export can't write over the profile's own file ([#207](https://github.com/SinaXhpm/submarine/pull/207));
  - a profile file that's busy for a moment no longer turns off Windows Hello unlock ([#208](https://github.com/SinaXhpm/submarine/pull/208));
  - a hostile server can't keep a login, a telnet or an RDP connect going forever, or slip a second request into an HTTP proxy's ([#209](https://github.com/SinaXhpm/submarine/pull/209));
  - a mirror's folder on this computer can't be a network share ([#210](https://github.com/SinaXhpm/submarine/pull/210));
  - a copy of a server keeps waiting for your OK where the original was waiting. The fork already did this ([#211](https://github.com/SinaXhpm/submarine/pull/211)).
- **Release builds** ([#221](https://github.com/SinaXhpm/submarine/pull/221)). The actions they use are pinned to exact versions, and the Android app, when it's built, is signed by a separate job that runs nothing else.
- **A mirror's folder must be on a drive letter**, on Windows. Some ways of writing a network share still got past the check from #210 and were looked up on the network. ([#41](https://github.com/paulm981/Submarine/issues/41))
- **Paste in the Library works like a paste.** A command's or note's **Paste** leaves out control characters, keeps several lines together where the program takes a paste as one block, and asks first where each line would run. **Run** works as before. ([#41](https://github.com/paulm981/Submarine/issues/41))
- **Unsent Live Edit changes are kept when you disconnect or lock the profile.** A copy with changes that never reached the server is moved to **Submarine unsent edits** in your Downloads folder, and the window says so, with a button to show it. ([#41](https://github.com/paulm981/Submarine/issues/41))

## v0.3.8-fork.11

### From the original project ([#41](https://github.com/paulm981/Submarine/issues/41))

- **RDP servers** ([#173](https://github.com/SinaXhpm/submarine/pull/173)). Add server has a **Type**: SSH, RDP, Telnet or VNC. An RDP server opens in this computer's Remote Desktop app (Remote Desktop Connection on Windows, Remmina or FreeRDP on Linux), straight or through an SSH server. The app asks for the password itself. Window size and what's shared are kept on this computer. Your Remote Desktop links stay as they are, beside RDP servers; joining the two comes next ([#42](https://github.com/paulm981/Submarine/issues/42)).
- **A built-in RDP client, experimental** ([#199](https://github.com/SinaXhpm/submarine/pull/199)). An RDP server can instead show its desktop in its own tab: choose **Open in** on the server. Your password and the server's certificate check stay in the app; the certificate is remembered like an SSH host key. It's off unless you choose it.
- **Telnet servers** ([#192](https://github.com/SinaXhpm/submarine/pull/192)) open in a terminal tab, for older network devices. Telnet isn't encrypted: anything you type, passwords too, crosses the network as plain text, and the form, the list and the tab say so. Going through an SSH server keeps the part up to that server encrypted.
- **VNC servers** ([#193](https://github.com/SinaXhpm/submarine/pull/193)) show their screen in the tab, straight or through an SSH server, with touch, zoom and a keyboard on a phone. Plain VNC isn't encrypted either.
- **A VNC server never uses a saved login.** VNC sends its password with weak protection and doesn't check the server's identity, so a login you also use elsewhere could be read on the way. Save the VNC password on the server itself, or type it when the tab asks. ([#41](https://github.com/paulm981/Submarine/issues/41))
- **A server another computer switches from SSH to telnet or VNC stays SSH here until you choose**, in a shared profile. Both would send its saved password where it could be read. The switch waits in **Waiting for your OK**, with the other held changes. Until then the server keeps its old port here too.
  - **Allow** makes the switch here as well.
  - **Keep it SSH** changes it back to SSH on the other computers too. ([#41](https://github.com/paulm981/Submarine/issues/41))
- **RDP servers and Remote Desktop links look different.** In the session tree, RDP, telnet and VNC servers show their type, as in the server list, and a telnet server its not-encrypted mark. Remote Desktop links say **LINK**, in the tree and the list. ([#41](https://github.com/paulm981/Submarine/issues/41))
- RDP, telnet and VNC servers don't go on Walls or into Broadcast, and can't be shared with AI tools: those work with SSH terminals.
- **Unlock a profile with Windows Hello** ([#195](https://github.com/SinaXhpm/submarine/pull/195)), or a fingerprint on Android. Turn it on for a profile in the profile panel, with its password once. The password isn't kept: a key locked by Windows Hello is, on this computer only, and it never syncs. Not offered on macOS or Linux.
- **Security updates** ([#198](https://github.com/SinaXhpm/submarine/pull/198)): the TLS library behind sync and the update check, with four advisories fixed, and the zip library.
- **The Android build**, when this fork's builds turn it on, uses the NDK it installs ([#196](https://github.com/SinaXhpm/submarine/pull/196)).

## v0.3.8-fork.10

### From the original project ([#41](https://github.com/paulm981/Submarine/issues/41))

- **A saved password at a password prompt** ([#182](https://github.com/SinaXhpm/submarine/pull/182)). When a terminal stops at a password prompt (sudo, dzdo, su, ssh), a **Saved password** button types a saved password there, without pressing Enter. It goes from your profile straight to the server; the window never sees it.
  - It offers this server's own password and its saved login. Another saved login is offered only when the prompt asks for that login's user by name, so a prompt can't fish for a password it has nothing to do with.
- **A color scheme of your own** ([#183](https://github.com/SinaXhpm/submarine/pull/183)). Settings › Terminal › Colors takes a Windows Terminal color scheme pasted as JSON. It stays on this computer; a server's own scheme is still one of the built-in ones, so it syncs. Also there: **Bold text in bright colors**, on by default.
- **Library commands for some servers** ([#185](https://github.com/SinaXhpm/submarine/pull/185)). A command can be for all servers, or only for the servers and folders you tick. A server's Library shows its own commands first, then the ones for all, and hides the rest. The choice syncs with the command.
- **Compare folders** ([#184](https://github.com/SinaXhpm/submarine/pull/184)). **Compare** in the file browser marks, in both panes, what is only on one side, a different size or kind, or newer or older. **Hide files that are the same** narrows the lists to the differences.
- **The path bar** ([#181](https://github.com/SinaXhpm/submarine/pull/181)): each folder in it opens with a click. The rest of the bar still edits the path as text.
- **Walls: choose the rows** ([#190](https://github.com/SinaXhpm/submarine/pull/190)). Beside **Cols**, **Rows** fits one to four rows on screen (more terminals scroll), or **Auto**. Rows now fit the Wall's height, so a Wall no longer scrolls when its terminals would fit. The choice isn't saved with a saved Wall yet.
- **Terminals:**
  - the shell gets a new size once it has held for a moment, so turning a phone or opening a panel no longer garbles the screen ([#188](https://github.com/SinaXhpm/submarine/pull/188));
  - a terminal at its bottom stays there when its box changes size ([#191](https://github.com/SinaXhpm/submarine/pull/191)).
- **Older network devices connect:** the SHA-1 group-exchange key exchange is offered, after all the others ([#189](https://github.com/SinaXhpm/submarine/pull/189)). The fork already offered the NIST curves, and still leaves out the weak 1024-bit group 1.
- **Windows:** calls between the window and the app take the faster path again ([#186](https://github.com/SinaXhpm/submarine/pull/186)).
- **Window buttons** show at any window width on the PC, and never on phones ([#187](https://github.com/SinaXhpm/submarine/pull/187)).

Not taken: [#180](https://github.com/SinaXhpm/submarine/pull/180) gives a terminal pinned to a Wall its own size back. The fork's Walls show the terminal itself rather than a second copy, so it already has one size.

## v0.3.8-fork.9

- **AI tools, safer** ([#85](https://github.com/paulm981/Submarine/issues/85)), from an independent security review:
  - **Stop ends the command on the server.** Stopping, unsharing, closing the AI tab or turning AI tools off no longer only stops Submarine waiting for the command.
  - **Allow can't be clicked by accident.** A double-click can no longer Allow the next request: Allow and Deny take a single click, and wait half a second after a request appears or moves.
  - **Hidden characters show.** The AI panel shows every hidden or invisible character in a command, on waiting, running and finished requests.
  - **More secrets are hidden from the AI:**
    - passwords on command lines (`--password`, `mysql -p…`, `sshpass -p`) and `DB_PASS=` and similar;
    - Apache password hashes and web tokens;
    - private keys in base64, including certificate-and-key bundles.
  - **The AI can't flush the audit log or tie up memory.** Every request counts toward the limit, commands are logged at most 4 KB with a fingerprint, three older logs are kept, and what one AI connection can make Submarine hold is capped.

## v0.3.8-fork.8

- **Two uploads to the same file:** the second one now asks before overwriting what the first one put there ([#84](https://github.com/paulm981/Submarine/issues/84)).
- **Duplicating a server that fails** no longer leaves a "deleted" record that syncs to your other devices.
- **Servers that open on launch** have their operating system checked on the port they connected to.
- **The check under a failed connection** ([#84](https://github.com/paulm981/Submarine/issues/84)):
  - a proxy saved without a port is checked at its usual port (1080 or 8080);
  - a jump host reached through a ProxyCommand isn't probed directly;
  - a name that doesn't resolve shows the reason the system gave;
  - lines from an old check no longer appear after the next attempt has started.

  The connect and the check now choose the route the same way.
- **Session tree:** with **Show only open** and a search, empty folders no longer show. Right-click › Open goes to an already-open server instead of opening it again.
- **Ctrl+Tab** to a tab that's part of a split keeps the split, as clicking it does.

## v0.3.8-fork.7

- **Broadcast takes your tabs into its Wall** ([#73](https://github.com/paulm981/Submarine/issues/73)). The title bar shows the Wall instead of a copy of every server as well. **Back to tabs** on the Wall's bar puts them back where they were, and closing the Wall asks whether to put them back as tabs or close them all. Connections stay up either way.
  - A terminal's ✕ on that Wall gives it its tab back instead of closing it.
- **A dot on a tab with new output** ([#70](https://github.com/paulm981/Submarine/issues/70)). A terminal you aren't looking at shows a dot on its tab, and on its server's tab (or its Wall's tab), when it prints something. The dot goes away when you look at it. Prompt redraws and the first second after you leave a tab don't count.
- **Drag a tab to move it** ([#71](https://github.com/paulm981/Submarine/issues/71)), in the title bar and among a server's terminals. Ctrl+Tab follows the new order. Esc puts it back. Without a mouse, use **Move left** and **Move right** in the tab's right-click menu.
- **Compact tabs** ([#71](https://github.com/paulm981/Submarine/issues/71)): a setting under Settings › UI Customization for flat tabs that fit more across (Home and Wall tabs too), with long names cut short and shown in full on hover.

- **Picking several terminals on a Wall** works as in the session tree ([#84](https://github.com/paulm981/Submarine/issues/84)). Shift-click picks the run from the last terminal you clicked, and a second Shift-click can make it shorter as well as longer. Turning Broadcast off, Clear, or pausing what you picked starts afresh.

## v0.3.8-fork.6

- **AI tools, first test** ([#32](https://github.com/paulm981/Submarine/issues/32), steps 1 and 2 of the MVP). Off by default: Settings › AI tools.
  - On, Home's menu lists **Claude Code** under AI tools when it's installed. It opens in a Home tab already connected to Submarine, through `submarine --mcp` over a local channel only: a socket only you can open on macOS and Linux, a named pipe locked to your account on Windows, and a token for each AI tab.
  - **Share with AI** on a server tab's toolbar lets that AI tab ask to run commands there. Each one waits in the **AI panel** (the title bar's AI button) until you click Allow or Deny; the keyboard can't approve anything. A command with sudo, dzdo, su, doas or pkexec is marked as asking for root.
  - Submarine runs it on its own SSH channel, with no terminal, a timeout and a 1 MB output cap. The AI gets the output with known secrets hidden; you see all of it, and how much was hidden.
  - Every request and decision goes in `ai-audit.log` in the log folder.
  - Sharing ends when you stop it, or when the AI tab or the server's tab closes or reconnects.

## v0.3.8-fork.5

- **Getting around many tabs** ([#75](https://github.com/paulm981/Submarine/issues/75)):
  - **Ctrl+Shift+K** opens All tabs with its search ready: type part of a name and press Enter to go there. Up and Down move through the matches.
  - **Ctrl+Tab** and **Ctrl+Shift+Tab** go to the next and previous tab, in the order the title bar shows them.
  - **Show only open** (the eye button in the session tree) hides the servers you don't have open, keeping their folders. In that view, double-clicking a server takes you to its tab, or to the Wall it's on.
- **A failed connect says why** ([#35](https://github.com/paulm981/Submarine/issues/35)). When a connect fails in a way that waiting can fix, Submarine checks whether the name resolves and the port answers, and says what it found under the error. Behind a jump host or a proxy it checks that instead; a ProxyCommand can't be checked. It runs beside the retry countdown, and not for a rejected login or host key.

## v0.3.8-fork.4

- **Two uploads to the same file no longer corrupt it** ([#45](https://github.com/paulm981/Submarine/issues/45)). An upload to a server file that another upload is still writing waits for the first to finish, at 0% until its turn. Cancel still stops it while it waits.
- **Small fixes** ([#53](https://github.com/paulm981/Submarine/issues/53)):
  - A server's OS badge no longer shows the old system after you change its port.
  - The Servers page goes back to the top when the folder you were in is deleted, here or on another computer.
  - **Save & open** on a saved Wall that is already open adds the servers you just added to it.
  - When the window asking about a new host key goes away, the other connections waiting on it still get the full 90 seconds to answer.
  - Duplicating a server in a shared profile no longer lets the copy run on-connect commands or port forwards that were still waiting for your approval on the original. The copy waits for its own approval.

## v0.3.8-fork.3

- **Pause several terminals on a Wall at once** ([#73](https://github.com/paulm981/Submarine/issues/73)). With Broadcast on, Ctrl-click (⌘-click on a Mac) terminal titles to pick several, or Shift-click for a run of them. The bar then offers **Pause** and **Resume** for the ones picked.
  - **Pause all** sits beside **Resume all**, so you can pause everything and resume just the few you want.
- **Close many tabs at once** from a tab's right-click menu ([#74](https://github.com/paulm981/Submarine/issues/74)): **Close other tabs**, **Close tabs to the right**, **Close disconnected tabs** and **Close all tabs**. With Walls open, the last one closes them too. One question first, saying how many are connected.

## v0.3.8-fork.2

- **Every pull request is checked** before it can be merged: the Rust tests on Linux and Windows, clippy (no new warnings), and the TypeScript check and page build. Since every merge is a release, a change that breaks any of them doesn't reach the team.

## v0.3.8-fork.1

- **Releases instead of build numbers.** Every change merged into main is now a release, numbered `v0.3.8-fork.1`, `v0.3.8-fork.2` and so on, shown in the title bar.
  - When the original project's version changes, the count starts again, as in `v0.3.9-fork.1`.
  - The profile screen says when there's a newer release. Builds up to 244 are told about it too.
  - The installers keep the same names in every release, so links to the latest release's files always get the newest.
- **No `.msi` any more.** Windows won't install an MSI over one with the same version, and every release of 0.3.8 has that version. The setup `.exe` installs over any earlier one, and runs silently with `/S` for installing on many PCs.
- **The "Latest build" page** isn't updated any more; it points to the releases.

## Build 244

### From the original project

- **Connecting.** A connect that times out, or a server that can't be reached yet, is tried again every 5 seconds, the first connect too ([#176](https://github.com/SinaXhpm/submarine/pull/176)).
  - The connect screen counts down to the next try, and **Cancel** stops it.
  - A rejected login, or a host key that wasn't accepted, isn't tried again.
  - Behind one of the fork's jump hosts, it tries again when the jump host couldn't be reached, not when logging in to it failed.
- **Phones.** The reconnect banner stays on one line ([#176](https://github.com/SinaXhpm/submarine/pull/176)).
- **Android.** `/` and `-` on the key bar ([#177](https://github.com/SinaXhpm/submarine/pull/177)).
- **README.** A section about Echoes ([#160](https://github.com/SinaXhpm/submarine/pull/160)).

Not taken: [#175](https://github.com/SinaXhpm/submarine/pull/175) types the on-connect commands once the terminal is open. The fork already waits until the shell has printed its login banner, which is later, so it keeps its own way.

## Build 243

- **Title bar.** The Home tab is a house icon, without the word "Home". Hovering over it still says what it is.

## Build 242

- **Servers grid.** The **Add folder** button is back, at the top level and inside a folder. A merge of the original project had dropped it.
- **Monitoring.** It refuses connections a server tries to open back to your computer, as terminals and file transfers already did.
- **SFTP:**
  - File times show seconds, so two saves in the same minute look different.
  - A line under the file list counts the folders and files and adds up their sizes. With a selection, it also shows the selection's size. Only files count towards a size, since a listing doesn't say what a folder holds.

## Build 241

- **Fork releases.** A tag such as `v0.3.8-fork.1` publishes a release with its build number in the title. [FORK.md](FORK.md#keeping-up-with-the-original-project) says how to make one.
- **Update notices** for releases go by build number:
  - Someone on a release is told about a newer release.
  - Someone on a later Latest build isn't told to "update" to an older release.
  - On Windows, a release shows and checks its whole version, `0.3.8-fork.1`, not the installer's `0.3.8`.
- **Pull requests** get a short checklist: a changelog line, and whether the change differs from the original project or could go back to it.

## Build 240

The version is 0.3.8. This build has everything from the original project up to #173, except three changes that aren't taken yet (see the end of this section).

### From the original project

- **Servers without SFTP.** Files work over shell commands on servers that have no SFTP ([#162](https://github.com/SinaXhpm/submarine/pull/162)). In SFTP root mode, such a server works through `sudo`.
- **`~/.ssh/config`:**
  - `Include` and `Match` are read, and host aliases are followed ([#164](https://github.com/SinaXhpm/submarine/pull/164)).
  - Connections go through `ProxyCommand` ([#165](https://github.com/SinaXhpm/submarine/pull/165)).
  - The fork's jump hosts work as before. A jump host that `~/.ssh/config` says to reach through `ProxyCommand` is reached that way, and still logs servers in a few at a time.
- **Connecting.** A connection that is set up quickly no longer misses its own result ([#167](https://github.com/SinaXhpm/submarine/pull/167)).
- **Terminal.** A scrollback setting, 10,000 lines by default ([#171](https://github.com/SinaXhpm/submarine/pull/171)).
- **Window.** A smaller minimum size, so window managers can tile it ([#172](https://github.com/SinaXhpm/submarine/pull/172)).
- **Android.** Export goes through the system picker, and the app stays out of Recents ([#158](https://github.com/SinaXhpm/submarine/pull/158)).

Not taken yet, each to be decided on its own:

- [#169](https://github.com/SinaXhpm/submarine/pull/169) ProxyJump;
- [#170](https://github.com/SinaXhpm/submarine/pull/170) certificates and `known_hosts`;
- [#173](https://github.com/SinaXhpm/submarine/pull/173) RDP servers.

### Fork

- **New documents.** [FORK.md](FORK.md) and this changelog, with pictures of what the fork adds. The README links to both.
- **Upstream notice.** "The original project has changes" now opens GitHub's view of those changes. It used to open the fork's page, where Sync fork would offer to discard the fork's own commits.

## Build 239

- **Docker tab:**
  - It works where only root may use Docker, through `sudo` or `dzdo`, and asks for the password where one is needed.
  - Live logs and container terminals work through root too.
  - Confirmations say what they will do, and "(as root)" when they run as root.
- **Compose.** Compose commands work with the `docker compose` plugin.
- **`sudo` passwords.** Some servers have `NOPASSWD` sudo rules for some commands but not others. There, a command that needs a password now asks for it, and a typed password is used.
- **macOS.** Open log folder works.

## Build 238

- **macOS paste.** Paste reads the clipboard; it used to say "clipboard read denied".
- **macOS typing.** Text fields no longer capitalize or correct what's typed, such as server names.

## Build 237

- **README.** It presents the fork as a cross-platform SSH client and session manager, lists what the fork adds, and has steps for the first open on macOS.

## Build 236

- **Walls:**
  - A line typed to all goes only to the terminals that were taking input when it began.
  - A terminal that starts partway through a line joins at the next one, because it just connected, reconnected or was resumed. It never gets only the end of a command. Its tile says "Next line".
  - Paste and Send follow the same rule.
  - Lines that continue onto the next one count as one line.
- **Terminal.** Floods of escape sequences that kept the window busy for minutes are ignored. They take under a second now.
- **Highlighting.** Rules written as regular expressions are off for now; one slow expression could freeze the window on every computer it synced to. Such rules are kept and listed as off.
- **Monitoring.** Resume all goes on past a server it can't reach.
- **Live Edit.** A remote file named like a Windows device, such as `COM1` or `nul.txt`, is refused.

## Before build 236

This is a summary of fork pull requests #1 to #22, October 10 to 15, 2026, by area.

- **Import.**
  - From MobaXterm, the import keeps these as they were:
    - nested folders;
    - saved logins;
    - jump hosts and their keys;
    - startup commands such as `dzdo su -`;
    - Remote Desktop sessions.
  - You choose the file, and a result screen says what came in.
- **Session tree.**
  - A tree with search beside the terminal.
  - Folders, servers and Remote Desktop links, managed by drag and drop, rename, move and delete.
  - OS badges.
- **Remote Desktop links.** Saved with your servers, and opened in Remote Desktop Connection on Windows.
- **Walls.**
  - Broadcast input: type to all, click into one, pause some.
  - Paste and Send to all.
  - Walls saved by name, and a folder opened as a Wall.
  - **Type to all** to go back after clicking into one terminal.
  - Jump hosts log in a few servers at a time.
- **Monitoring.** Servers behind a jump host can be monitored.
- **Root.** SFTP root mode and Info panel actions work through `sudo` or `dzdo`, without a password where `dzdo` allows only `su -`.
- **Home view.** Terminals on your own computer, with one grouped list of shells on every system and each WSL distribution by name.
- **Terminal.**
  - xterm.js 6, drawn on the GPU.
  - Color schemes, and a scheme per server.
  - Syntax highlighting, with sets per kind of device and per server, and rules of your own.
  - Output paced to what the window has drawn.
  - The app's own dark right-click menus, and no right-click or F5 that reloads the app.
- **Sync.** Profiles sync through a folder or git repository you own. The original project's hosted cloud is off by default.
- **Builds and updates.** A build from every merge to main, with a build number. Update notices point at this fork.
- **Troubleshooting.** A log on your computer, a freeze watchdog, and Copy diagnostics with names replaced.
- **Security, on Windows:**
  - Live Edit opens an editor and never runs the file.
  - The Local pane asks before it runs a program.
  - Downloads are marked as from the internet.
- **Security, everywhere:**
  - File names can't hide behind lookalike characters.
  - A server that shows a different kind of key is a warning.
- **Merges.** The original project merged in up to its #157 ([fork PR #16](https://github.com/paulm981/Submarine/pull/16)).
- **Settings.**
  - Stop asking before closing a connected session.
  - Paste on Windows and Linux reads the clipboard through the app.
