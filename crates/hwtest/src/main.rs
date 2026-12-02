use openicue_core::bus::{Bus, BusError, StickAddr};
use openicue_core::effects::{Effect, Rgb, Settings, ALL_EFFECTS};
use openicue_core::order::StickOrder;
use openicue_core::pawnio::{OpenError, PawnIoBus};
use openicue_core::{ram, system};
use std::process::exit;

/// NTSTATUS STATUS_ACCESS_DENIED, as `NtOpenFile` returns it.
const STATUS_ACCESS_DENIED: i32 = 0xC000_0022_u32 as i32;

const USAGE: &str = "usage: openicue-hwtest detect | info | idblock | one <58-5F> | effect <name> | sync <name> | save <name> | stop";
/// How long the `sync` test draws before it stops.
const SYNC_TEST: std::time::Duration = std::time::Duration::from_secs(30);
const SYNC_FRAME: std::time::Duration = std::time::Duration::from_millis(100);

enum Command {
    Detect,
    Info,
    IdBlock,
    One(StickAddr),
    Effect(Effect),
    Sync(Effect),
    Save(Effect),
    Stop,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let command = parse(&args).unwrap_or_else(|message| {
        eprintln!("{message}");
        exit(2);
    });
    // These two don't need the driver, so they run before it opens.
    match command {
        Command::Save(chosen) => return save(chosen),
        Command::Stop => return stop(),
        _ => {}
    }
    let mut bus = PawnIoBus::open().unwrap_or_else(|error| {
        match error {
            OpenError::Failed(BusError::Os(STATUS_ACCESS_DENIED)) => {
                eprintln!("PawnIO refused access. Run this from an admin terminal.")
            }
            OpenError::NoDriver => eprintln!("PawnIO isn't installed or isn't running."),
            OpenError::UnsupportedChipset => {
                eprintln!("This PC's SMBus controller isn't supported.")
            }
            OpenError::Failed(error) => eprintln!("PawnIO couldn't be used: {error:?}"),
        }
        exit(1);
    });
    println!("Controller: {}", bus.controller().label());
    match command {
        Command::Detect => detect(&mut bus),
        Command::Info => info(&mut bus),
        Command::IdBlock => id_block(&mut bus),
        Command::One(addr) => one_stick(&mut bus, addr),
        Command::Effect(chosen) => effect(&mut bus, chosen),
        Command::Sync(chosen) => sync(&mut bus, chosen),
        Command::Save(_) | Command::Stop => unreachable!("handled before the driver opens"),
    }
}

/// Checks the arguments without touching the driver.
fn parse(args: &[&str]) -> Result<Command, String> {
    match args {
        ["detect"] => Ok(Command::Detect),
        ["info"] => Ok(Command::Info),
        ["idblock"] => Ok(Command::IdBlock),
        ["one", address] => u8::from_str_radix(address, 16)
            .ok()
            .and_then(StickAddr::new)
            .map(Command::One)
            .ok_or_else(|| "address must be hex from 58 to 5F, such as 58".to_string()),
        ["effect", name] => Effect::from_name(name)
            .filter(|e| !e.is_custom())
            .map(Command::Effect)
            .ok_or_else(|| {
                let names: Vec<&str> =
                    ALL_EFFECTS.iter().filter(|e| !e.is_custom()).map(|e| e.name()).collect();
                format!("unknown effect. Choose from {names:?}")
            }),
        ["sync", name] => Effect::from_name(name)
            .filter(|e| !e.is_custom())
            .map(Command::Sync)
            .ok_or_else(|| {
                let names: Vec<&str> =
                    ALL_EFFECTS.iter().filter(|e| !e.is_custom()).map(|e| e.name()).collect();
                format!("unknown effect. Choose from {names:?}")
            }),
        ["save", name] => Effect::from_name(name).map(Command::Save).ok_or_else(|| {
            let names: Vec<&str> = ALL_EFFECTS.iter().map(|e| e.name()).collect();
            format!("unknown effect. Choose from {names:?}")
        }),
        ["stop"] => Ok(Command::Stop),
        _ => Err(USAGE.to_string()),
    }
}

/// Test: draws a built-in effect in software on every stick from one clock,
/// like the engine's custom effects, for 30 s. Holds the engine claim so no
/// other openiCUE process writes meanwhile. Direct writes don't commit, so
/// nothing is saved to the sticks' memory.
fn sync(bus: &mut dyn Bus, chosen: Effect) {
    if openicue_core::control::stop_engine(std::time::Duration::from_secs(2)).is_err() {
        eprintln!("The background engine didn't stop. Nothing written.");
        exit(1);
    }
    let Ok(Some(_claim)) = system::claim_engine() else {
        eprintln!("Another openiCUE process is using the RAM. Nothing written.");
        exit(1);
    };
    let infos = ram::sticks(bus);
    let settings = Settings { effect: chosen, ..Settings::default() }.normalized();
    // Frame row `p` goes to the stick in slot `p`, as in the engine.
    let order = StickOrder::or_identity(system::load_order(), infos.len());
    let targets = order.frame_targets(openicue_core::frames::STICKS_IN_FRAME);
    println!("Drawing {} in sync on {} sticks for {} s...", chosen.name(), infos.len(), SYNC_TEST.as_secs());
    let start = std::time::Instant::now();
    let mut failures = 0;
    while start.elapsed() < SYNC_TEST {
        let frame_start = std::time::Instant::now();
        let frame = openicue_core::frames::render(&settings, start.elapsed().as_secs_f32());
        for &(row, stick) in &targets {
            if ram::write_direct(bus, &infos[stick], &frame[row]).is_err() {
                failures += 1;
            }
        }
        std::thread::sleep(SYNC_FRAME.saturating_sub(frame_start.elapsed()));
    }
    println!("Done, {failures} failed writes. The sticks keep the last frame until you apply an effect.");
}

/// Saves the effect, with default options, for the engine to use.
fn save(chosen: Effect) {
    let settings = Settings { effect: chosen, ..Settings::default() }.normalized();
    match system::save_settings(&settings) {
        Ok(()) => {}
        Err(system::ERROR_DATA_DIR_UNTRUSTED) => {
            eprintln!("C:\\ProgramData\\openiCUE was not created by an admin. Delete it, then retry.");
            exit(1);
        }
        Err(code) => {
            eprintln!("Could not save settings: Windows error {code}. Is this an admin terminal?");
            exit(1);
        }
    }
    println!("Saved {}", chosen.name());
}

/// Asks a running engine to stop. Does nothing if none is running.
fn stop() {
    match system::open_stop_event() {
        Ok(event) => {
            event.signal();
            if !event.already_existed() {
                println!("No engine is running.");
            }
        }
        Err(code) => {
            eprintln!("Could not open the stop event: Windows error {code}. Is this an admin terminal?");
            exit(1);
        }
    }
}

/// Read-only: reads the two ID registers and writes nothing.
fn detect(bus: &mut dyn Bus) {
    let sticks = ram::detect(bus);
    println!("Found {} sticks:", sticks.len());
    for stick in sticks {
        println!("  {:#04x}", stick.get());
    }
}

/// Reads the device info block of every detected stick. Changes no lighting.
fn info(bus: &mut dyn Bus) {
    for stick in ram::detect(bus) {
        match ram::read_info(bus, stick) {
            Ok(info) => println!(
                "{:#04x}: product {:#06x}, protocol {}",
                info.addr().get(), info.product_id(), info.protocol()
            ),
            Err(error) => println!("{:#04x}: {error:?}", stick.get()),
        }
    }
}

/// Prints every detected stick's raw device info block, for any product.
/// Selects the block to read but changes no lighting.
fn id_block(bus: &mut dyn Bus) {
    for stick in ram::detect(bus) {
        match ram::read_info_block(bus, stick) {
            Ok((data, checksum_ok)) => {
                let hex: Vec<String> = data.iter().map(|b| format!("{b:02X}")).collect();
                println!("{:#04x}: {}", stick.get(), hex.join(" "));
                println!(
                    "  vendor {:#06x}, product {:#06x}, firmware {}.{}.{}, protocol {}, checksum {}",
                    u16::from_le_bytes([data[0], data[1]]),
                    u16::from_le_bytes([data[2], data[3]]),
                    data[9],
                    data[8],
                    u16::from_le_bytes([data[10], data[11]]),
                    data[28],
                    if checksum_ok { "ok" } else { "MISMATCH" },
                );
            }
            Err(error) => println!("{:#04x}: {error:?}", stick.get()),
        }
    }
}

/// Writes one static red color to one detected stick.
fn one_stick(bus: &mut dyn Bus, addr: StickAddr) {
    if !ram::detect(bus).contains(&addr) {
        eprintln!("{:#04x} did not pass detection. Nothing written.", addr.get());
        exit(1);
    }
    let info = match ram::read_info(bus, addr) {
        Ok(info) => info,
        Err(error) => {
            eprintln!("{:#04x}: device info failed: {error:?}", addr.get());
            exit(1);
        }
    };
    let settings = Settings { effect: Effect::Static, color1: Rgb(255, 0, 0), ..Settings::default() };
    let mut trace = Trace { inner: bus, count: 0 };
    let result = ram::apply_builtin(&mut trace, &info, &settings);
    println!("{result:?} after {} transfers", trace.count);
}

/// Passes transfers through and prints each one that fails, so a hardware
/// error names its register. It adds no transfers of its own.
struct Trace<'a> {
    inner: &'a mut dyn Bus,
    count: usize,
}

impl Trace<'_> {
    fn note<T>(&mut self, result: Result<T, BusError>, what: String) -> Result<T, BusError> {
        self.count += 1;
        if let Err(error) = &result {
            eprintln!("  transfer {}: {what} -> {error:?}", self.count);
        }
        result
    }
}

impl Bus for Trace<'_> {
    fn read_byte(&mut self, addr: StickAddr, reg: u8) -> Result<u8, BusError> {
        let result = self.inner.read_byte(addr, reg);
        self.note(result, format!("read {:#04x} reg {reg:#04x}", addr.get()))
    }
    fn write_byte(&mut self, addr: StickAddr, reg: u8, value: u8) -> Result<(), BusError> {
        let result = self.inner.write_byte(addr, reg, value);
        self.note(result, format!("write {:#04x} reg {reg:#04x} = {value:#04x}", addr.get()))
    }
    fn write_block(&mut self, addr: StickAddr, reg: u8, data: &[u8]) -> Result<(), BusError> {
        let result = self.inner.write_block(addr, reg, data);
        self.note(result, format!("block {:#04x} reg {reg:#04x}, {} bytes", addr.get(), data.len()))
    }
}

/// Applies a built-in effect to every detected stick.
fn effect(bus: &mut dyn Bus, chosen: Effect) {
    let settings = Settings { effect: chosen, ..Settings::default() };
    let mut trace = Trace { inner: bus, count: 0 };
    let mut infos = Vec::new();
    for stick in ram::detect(&mut trace) {
        match ram::read_info(&mut trace, stick) {
            Ok(info) => infos.push(info),
            Err(error) => println!("{:#04x}: {error:?}", stick.get()),
        }
    }
    // All sticks at once, so their animations start in sync.
    for (info, result) in infos.iter().zip(ram::apply_builtin_all(&mut trace, &infos, &settings)) {
        println!("{:#04x}: {result:?}", info.addr().get());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_commands_are_rejected_before_opening_the_driver() {
        assert!(parse(&["write"]).is_err());
        assert!(parse(&[]).is_err());
    }

    #[test]
    fn one_only_accepts_stick_addresses() {
        assert!(matches!(parse(&["one", "58"]), Ok(Command::One(a)) if a.get() == 0x58));
        assert!(parse(&["one", "57"]).is_err());
        assert!(parse(&["one", "60"]).is_err());
        assert!(parse(&["one", "zz"]).is_err());
    }

    #[test]
    fn effect_only_accepts_built_in_effects() {
        assert!(matches!(parse(&["effect", "rainbow"]), Ok(Command::Effect(Effect::Rainbow))));
        assert!(parse(&["effect", "breathing"]).is_err());
        assert!(parse(&["effect", "nope"]).is_err());
    }

    #[test]
    fn save_accepts_every_effect_including_custom_ones() {
        for chosen in ALL_EFFECTS {
            assert!(matches!(parse(&["save", chosen.name()]), Ok(Command::Save(e)) if e == chosen));
        }
        assert!(parse(&["save", "nope"]).is_err());
        assert!(parse(&["save"]).is_err());
        assert!(parse(&["save", "rainbow", "extra"]).is_err());
    }

    #[test]
    fn stop_takes_no_arguments() {
        assert!(matches!(parse(&["stop"]), Ok(Command::Stop)));
        assert!(parse(&["stop", "now"]).is_err());
    }

    #[test]
    fn access_denied_matches_the_observed_code() {
        assert_eq!(STATUS_ACCESS_DENIED, -1073741790);
    }
}
