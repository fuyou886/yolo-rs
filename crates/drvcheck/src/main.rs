//! drvcheck — service.sh gate for the paradise driver (SDK path).
//!
//! Builds a `paradise_driver` via libparadise_api.a (its ctor installs the
//! driver fd and prints its own diagnostics) and probes `is_process_alive` on
//! our own pid. Exit 0 only when both steps work — service.sh runs
//! `drvcheck && run.sh daemon`.
//!
//! Output format mirrors the original binary's `conn=%d alive=%d` line.
use paradise_sdk::Paradise;
fn main() {
    let Some(drv) = Paradise::install() else {
        println!("conn=0 alive=0");
        std::process::exit(1);
    };
    let pid = std::process::id();
    match drv.is_process_alive(pid) {
        Some(true) => {
            println!("conn=1 alive=1");
            std::process::exit(0);
        }
        _ => {
            println!("conn=1 alive=0");
            std::process::exit(1);
        }
    }
}