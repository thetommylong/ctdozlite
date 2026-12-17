//! Linux X11 helpers for window-manager state that winit does not clear.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ClientMessageEvent, ConnectionExt, EventMask};

/// Remove `_NET_WM_STATE_DEMANDS_ATTENTION` for the egui window.
///
/// winit's `request_user_attention(None)` only clears ICCCM `WM_HINTS` urgency.
/// KWin/Plasma often keeps the EWMH demands-attention state until focus — and
/// egui `focused` can stay false (FocusFollowsMouse, Below, toast click), so
/// urgency never clears unless we send the ClientMessage ourselves.
pub fn clear_demands_attention(frame: &impl HasWindowHandle) {
    let Ok(handle) = frame.window_handle() else {
        return;
    };
    let window = match handle.as_raw() {
        RawWindowHandle::Xlib(h) => h.window as u32,
        RawWindowHandle::Xcb(h) => h.window.get(),
        _ => return,
    };
    let Ok((conn, screen_num)) = x11rb::connect(None) else {
        return;
    };
    let Some(screen) = conn.setup().roots.get(screen_num) else {
        return;
    };
    let Ok(net_wm_state) = conn.intern_atom(false, b"_NET_WM_STATE") else {
        return;
    };
    let Ok(demands) = conn.intern_atom(false, b"_NET_WM_STATE_DEMANDS_ATTENTION") else {
        return;
    };
    let Ok(net_wm_state) = net_wm_state.reply() else {
        return;
    };
    let Ok(demands) = demands.reply() else {
        return;
    };
    // data[0] = _NET_WM_STATE_REMOVE
    let event = ClientMessageEvent::new(
        32,
        window,
        net_wm_state.atom,
        [0, demands.atom, 0, 1, 0],
    );
    let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
    let _ = conn.send_event(false, screen.root, mask, event);
    let _ = conn.flush();
}
