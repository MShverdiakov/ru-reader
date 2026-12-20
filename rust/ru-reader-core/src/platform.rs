use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use anyhow::{bail, Result};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, GetAsyncKeyState, VK_CAPITAL,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, SetWindowsHookExW, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN,
    WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

const VK_CONTROL: u8 = 0x11;
const VK_C: u8 = 0x43;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const LLKHF_INJECTED: u32 = 0x10;

const VK_LSHIFT: i32 = 0xA0;
const VK_RSHIFT: i32 = 0xA1;
const VK_LCONTROL: i32 = 0xA2;
const VK_RCONTROL: i32 = 0xA3;
const VK_LMENU: i32 = 0xA4;
const VK_RMENU: i32 = 0xA5;
const VK_LWIN: i32 = 0x5B;
const VK_RWIN: i32 = 0x5C;

#[derive(Clone, Copy, Default, PartialEq)]
struct Mods {
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
}

fn parse_key(part: &str) -> Option<u32> {
    match part {
        "space" => Some(0x20),
        "esc" | "escape" => Some(0x1B),
        "enter" | "return" => Some(0x0D),
        "tab" => Some(0x09),
        "pause" => Some(0x13),
        "insert" => Some(0x2D),
        "home" => Some(0x24),
        "end" => Some(0x23),
        "pageup" => Some(0x21),
        "pagedown" => Some(0x22),
        _ => match part.chars().count() {
            1 if part.chars().all(|ch| ch.is_ascii_alphanumeric()) => {
                Some(part.as_bytes()[0].to_ascii_uppercase() as u32)
            }
            _ => {
                let number = part.strip_prefix('f')?.parse::<u32>().ok()?;
                (1..=24).contains(&number).then_some(0x6F + number)
            }
        }
    }
}

struct HookState {
    tx: Sender<()>,
    key: u32,
    mods: Mods,
    caps: bool,
    caps_down: bool,
    caps_fired: bool,
}

static HOOK_STATE: OnceLock<Mutex<HookState>> = OnceLock::new();
static ALLOW_INJECTED: OnceLock<bool> = OnceLock::new();

fn injected_allowed() -> bool {
    *ALLOW_INJECTED.get_or_init(|| {
        std::env::var_os("RU_READER_ALLOW_INJECTED")
            .map(|value| !value.is_empty() && value != "0")
            .unwrap_or(false)
    })
}

fn down(vk: i32) -> bool {
    unsafe { GetAsyncKeyState(vk) & 0x8000u16 as i16 != 0 }
}

fn mods_match(required: Mods) -> bool {
    let (ctrl, alt) = (down(VK_LCONTROL) || down(VK_RCONTROL), down(VK_LMENU) || down(VK_RMENU));
    Mods {
        ctrl,
        alt,
        shift: down(VK_LSHIFT) || down(VK_RSHIFT),
        win: down(VK_LWIN) || down(VK_RWIN),
    } == required
}

unsafe extern "system" fn keyboard_hook(code: i32, wparam: usize, lparam: isize) -> isize {
    let next = unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    if code < 0 {
        return next;
    }
    let info = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
    if info.flags & LLKHF_INJECTED != 0 && !injected_allowed() {
        return next;
    }
    let Some(state) = HOOK_STATE.get() else {
        return next;
    };
    let Ok(mut state) = state.lock() else {
        return next;
    };
    let caps_key = state.caps && info.vkCode == VK_CAPITAL as u32;
    match wparam as u32 {
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            if caps_key {
                state.caps_down = true;
                state.caps_fired = false;
                return 1;
            }
            let fire = if state.caps {
                state.caps_down
            } else {
                mods_match(state.mods)
            };
            if info.vkCode == state.key && fire {
                state.caps_fired = state.caps;
                let _ = state.tx.send(());
                return 1;
            }
        }
        WM_KEYUP | WM_SYSKEYUP if caps_key => {
            let tap = !state.caps_fired;
            state.caps_down = false;
            state.caps_fired = false;
            if tap {
                unsafe {
                    keybd_event(VK_CAPITAL as u8, 0, 0, 0);
                    keybd_event(VK_CAPITAL as u8, 0, KEYEVENTF_KEYUP, 0);
                }
            }
            return 1;
        }
        _ => {}
    }
    next
}

pub fn register_hotkey(combo: &str, tx: Sender<()>) -> Result<()> {
    let mut mods = Mods::default();
    let mut key = None;
    let mut caps = false;
    for raw in combo.to_lowercase().replace(' ', "").split('+') {
        match raw {
            "" => {}
            "caps" => caps = true,
            "ctrl" | "control" => mods.ctrl = true,
            "alt" => mods.alt = true,
            "shift" => mods.shift = true,
            "win" | "super" => mods.win = true,
            _ => match parse_key(raw) {
                Some(code) => key = Some(code),
                None => bail!("cannot parse hotkey part: {raw}"),
            },
        }
    }
    let key = key.ok_or_else(|| anyhow::anyhow!("hotkey has no key: {combo}"))?;
    HOOK_STATE
        .set(Mutex::new(HookState {
            tx,
            key,
            mods,
            caps,
            caps_down: false,
            caps_fired: false,
        }))
        .map_err(|_| anyhow::anyhow!("hotkey is already registered"))?;
    let (ready_tx, ready_rx) = channel();
    thread::Builder::new()
        .name("hotkey".into())
        .spawn(move || {
            let hook = unsafe {
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), std::ptr::null_mut(), 0)
            };
            let _ = ready_tx.send(!hook.is_null());
            if hook.is_null() {
                return;
            }
            let mut message: MSG = unsafe { std::mem::zeroed() };
            while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) } > 0 {}
        })?;
    match ready_rx.recv_timeout(Duration::from_secs(2)) {
        Ok(true) => Ok(()),
        _ => bail!("cannot install the keyboard hook for {combo}"),
    }
}

pub fn read_selection() -> Option<String> {
    let mut clipboard = arboard::Clipboard::new().ok()?;
    let previous = clipboard.get_text().ok();
    unsafe {
        keybd_event(VK_CONTROL, 0, 0, 0);
        keybd_event(VK_C, 0, 0, 0);
        keybd_event(VK_C, 0, KEYEVENTF_KEYUP, 0);
        keybd_event(VK_CONTROL, 0, KEYEVENTF_KEYUP, 0);
    }
    thread::sleep(Duration::from_millis(160));
    let selected = clipboard.get_text().ok();
    if let Some(previous) = previous {
        let _ = clipboard.set_text(previous);
    } else {
        let _ = clipboard.clear();
    }
    selected.filter(|text| !text.trim().is_empty())
}

pub fn read_clipboard() -> Option<String> {
    arboard::Clipboard::new()
        .ok()?
        .get_text()
        .ok()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}
