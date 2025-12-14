use core::protocol::{InputEvent, InputEventType};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, 
    KEYBDINPUT, MOUSEINPUT, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    VIRTUAL_KEY, KEYEVENTF_EXTENDEDKEY
};
use std::mem::size_of;

pub fn handle_input(event: InputEvent) {
    let mut input = INPUT {
        r#type: if matches!(event.event_type, InputEventType::MouseMove | InputEventType::MouseDown(_) | InputEventType::MouseUp(_) | InputEventType::Scroll(_,_)) { INPUT_MOUSE } else { INPUT_KEYBOARD },
        Anonymous: INPUT_0 { ..Default::default() },
    };

    match event.event_type {
        InputEventType::MouseMove => {
            let dx = (event.x * 65535.0) as i32;
            let dy = (event.y * 65535.0) as i32;
            input.Anonymous.mi = MOUSEINPUT {
                dx, dy, mouseData: 0, dwFlags: MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MOVE, time: 0, dwExtraInfo: 0 
            };
        },
        InputEventType::MouseDown(btn) => {
             input.Anonymous.mi = MOUSEINPUT {
                dx: 0, dy: 0, mouseData: 0, 
                dwFlags: if btn == 0 { MOUSEEVENTF_LEFTDOWN } else { 0 }, // Simplify for demo
                time: 0, dwExtraInfo: 0
            };
        },
        InputEventType::MouseUp(btn) => {
             input.Anonymous.mi = MOUSEINPUT {
                dx: 0, dy: 0, mouseData: 0, 
                dwFlags: if btn == 0 { MOUSEEVENTF_LEFTUP } else { 0 },
                time: 0, dwExtraInfo: 0
            };
        },
        InputEventType::KeyDown(vk) => {
             input.Anonymous.ki = KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk as u16), wScan: 0, dwFlags: KEYEVENTF_EXTENDEDKEY, time: 0, dwExtraInfo: 0
            };
        },
        InputEventType::KeyUp(vk) => {
             input.Anonymous.ki = KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk as u16), wScan: 0, dwFlags: KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY, time: 0, dwExtraInfo: 0
            };
        },
        _ => {}
    }

    unsafe {
        SendInput(&[input], size_of::<INPUT>() as i32);
    }
}
