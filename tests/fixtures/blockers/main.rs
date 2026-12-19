// One of each source-level blocker. Expected: R001 R002 R003 R004 R005 R006 R008 R009 R012 R013 R014 R015
use std::arch::x86_64::_mm_add_ps;
use std::process::Command;

union Bits { i: u32, f: f32 }

static mut COUNTER: u32 = 0;

#[repr(packed)]
struct Packed(u8, u32);

#[repr(C)]
enum Color { Red, Green }

#[derive(Debug, Serialize)]
struct Config { name: String }

#[tokio::main]
async fn main() {
    unsafe { core::arch::asm!("nop") };
    let _logo = include_bytes!("logo.png");
}

extern "system" {
    static ERRNO: i32;
}

trait Plant {}
trait Watered {}
impl Watered for dyn Plant {}
