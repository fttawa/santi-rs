// Included by the publication tool after the book modules and dispatch table.
// Strings remain live through the next synchronous call. The browser copies
// them before making another call, and never writes into Rust's memory.
use std::cell::RefCell;

thread_local! {
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn send(value: String) -> u64 {
    let len = value.len() as u64;
    let address = value.as_ptr() as u64;
    OUTPUT.with(|buffer| *buffer.borrow_mut() = value);
    (len << 32) | address
}

#[unsafe(no_mangle)]
pub extern "C" fn run(page: u32, other: u32) -> u64 {
    send(dispatch(page, other != 0))
}

#[unsafe(no_mangle)]
pub extern "C" fn orbit(offset_milli: u32) -> u64 {
    send(orbit::trace(offset_milli).map_or_else(String::new, |t| t.json()))
}
