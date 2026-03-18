use std::env;
use std::fs;
use std::path::Path;
use std::process;

use asm::assemble;
use processor::cpu::DEFAULT_MEMORY_SIZE;
use processor::decode;
use processor::Cpu;
use trit_core::Word;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        process::exit(1);
    }

    let result = match args[1].as_str() {
        "run" => cmd_run(&args[2..]),
        "asm" => cmd_asm(&args[2..]),
        "disasm" => cmd_disasm(&args[2..]),
        "gui" => cmd_gui(&args[2..]),
        "help" | "--help" | "-h" => {
            print_usage();
            Ok(())
        }
        other => {
            eprintln!("unknown command: {other}");
            print_usage();
            process::exit(1);
        }
    };

    if let Err(e) = result {
        eprintln!("error: {e}");
        process::exit(1);
    }
}

fn print_usage() {
    eprintln!("trits - Balanced Ternary Processor Simulator");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  trits run <file.tasm|file.tbin> [options]");
    eprintln!("  trits asm <file.tasm> [-o <output.tbin>]");
    eprintln!("  trits disasm <file.tbin>");
    eprintln!("  trits gui [file.tasm|file.tbin]");
    eprintln!();
    eprintln!("The GUI includes a virtual display window for memory-mapped framebuffer output.");
    eprintln!("Set memory addresses 65500-65503 to configure (FB_BASE, WIDTH, HEIGHT, ENABLE).");
    eprintln!();
    eprintln!("Run options:");
    eprintln!("  --memory <size>    Memory size in words (default: {DEFAULT_MEMORY_SIZE})");
    eprintln!("  --trace            Print each instruction as it executes");
    eprintln!("  --dump-regs        Dump registers after execution");
    eprintln!("  --max-cycles <n>   Stop after n cycles (default: unlimited)");
}

// ============================================================
// run command
// ============================================================

fn cmd_run(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        return Err("run: expected input file".into());
    }

    let input = &args[0];
    let mut memory_size = DEFAULT_MEMORY_SIZE;
    let mut trace = false;
    let mut dump_regs = false;
    let mut max_cycles: Option<u64> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--memory" => {
                i += 1;
                memory_size = args
                    .get(i)
                    .ok_or("--memory requires a value")?
                    .parse()
                    .map_err(|e| format!("invalid memory size: {e}"))?;
            }
            "--trace" => trace = true,
            "--dump-regs" | "--dump" => dump_regs = true,
            "--max-cycles" => {
                i += 1;
                max_cycles = Some(
                    args.get(i)
                        .ok_or("--max-cycles requires a value")?
                        .parse()
                        .map_err(|e| format!("invalid max-cycles: {e}"))?,
                );
            }
            other => return Err(format!("unknown option: {other}")),
        }
        i += 1;
    }

    let program = load_program(input)?;

    let mut cpu = Cpu::new(memory_size);
    cpu.load_program(&program);

    // Run
    loop {
        if cpu.halted {
            break;
        }

        if let Some(max) = max_cycles {
            if cpu.cycle_count >= max {
                eprintln!("stopped after {max} cycles");
                break;
            }
        }

        if trace {
            let pc = cpu.pc.to_i64();
            let word = cpu
                .memory
                .read(cpu.pc)
                .map_err(|e| format!("fetch error at PC={pc}: {e}"))?;
            let instr = decode::decode(word);
            eprintln!("[{pc:>6}] {instr:?}");
        }

        match cpu.step() {
            Ok(processor::ExecuteResult::Halt) => break,
            Ok(processor::ExecuteResult::Continue) => {}
            Err(e) => {
                eprintln!("runtime error at PC={}: {e}", cpu.pc.to_i64());
                dump_registers(&cpu);
                return Err(format!("execution failed: {e}"));
            }
        }
    }

    if dump_regs {
        dump_registers(&cpu);
    }

    eprintln!("halted after {} cycles", cpu.cycle_count);
    Ok(())
}

// ============================================================
// asm command
// ============================================================

fn cmd_asm(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        return Err("asm: expected input file".into());
    }

    let input = &args[0];
    let mut output = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                i += 1;
                output = Some(
                    args.get(i)
                        .ok_or("-o requires an output path")?
                        .clone(),
                );
            }
            other => return Err(format!("unknown option: {other}")),
        }
        i += 1;
    }

    let output = output.unwrap_or_else(|| {
        let p = Path::new(input).with_extension("tbin");
        p.to_string_lossy().into_owned()
    });

    let source = fs::read_to_string(input).map_err(|e| format!("cannot read {input}: {e}"))?;

    let result = assemble(&source).map_err(|e| format!("assembly error: {e}"))?;

    write_tbin(&output, &result.words)?;

    eprintln!(
        "assembled {} words -> {}",
        result.words.len(),
        output
    );
    Ok(())
}

// ============================================================
// disasm command
// ============================================================

fn cmd_disasm(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        return Err("disasm: expected input file".into());
    }

    let input = &args[0];
    let words = load_tbin(input)?;

    for (i, word) in words.iter().enumerate() {
        let instr = decode::decode(*word);
        println!("{i:>6}: {instr:?}");
    }

    Ok(())
}

// ============================================================
// Binary format (.tbin)
// ============================================================
// Header: magic "TBIN" (4 bytes) + version u32 LE (1) + word_count u64 LE
// Body: word_count * 8 bytes (each Word as u64 LE)

const TBIN_MAGIC: &[u8; 4] = b"TBIN";
const TBIN_VERSION: u32 = 1;

fn write_tbin(path: &str, words: &[Word]) -> Result<(), String> {
    let mut buf = Vec::with_capacity(16 + words.len() * 8);
    buf.extend_from_slice(TBIN_MAGIC);
    buf.extend_from_slice(&TBIN_VERSION.to_le_bytes());
    buf.extend_from_slice(&(words.len() as u64).to_le_bytes());
    for w in words {
        buf.extend_from_slice(&w.raw().to_le_bytes());
    }
    fs::write(path, &buf).map_err(|e| format!("cannot write {path}: {e}"))
}

fn load_tbin(path: &str) -> Result<Vec<Word>, String> {
    let data = fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    if data.len() < 16 {
        return Err("invalid tbin file: too short".into());
    }
    if &data[0..4] != TBIN_MAGIC {
        return Err("invalid tbin file: bad magic".into());
    }
    let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
    if version != TBIN_VERSION {
        return Err(format!("unsupported tbin version: {version}"));
    }
    let word_count = u64::from_le_bytes(data[8..16].try_into().unwrap()) as usize;
    if data.len() < 16 + word_count * 8 {
        return Err("invalid tbin file: truncated".into());
    }
    let mut words = Vec::with_capacity(word_count);
    for i in 0..word_count {
        let offset = 16 + i * 8;
        let raw = u64::from_le_bytes(data[offset..offset + 8].try_into().unwrap());
        words.push(Word::from_raw(raw));
    }
    Ok(words)
}

// ============================================================
// Helpers
// ============================================================

fn load_program(path: &str) -> Result<Vec<Word>, String> {
    if path.ends_with(".tbin") {
        load_tbin(path)
    } else {
        // Assume assembly source
        let source =
            fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
        let result = assemble(&source).map_err(|e| format!("assembly error: {e}"))?;
        Ok(result.words)
    }
}

// ============================================================
// gui command
// ============================================================

fn cmd_gui(args: &[String]) -> Result<(), String> {
    let (source, words) = if let Some(input) = args.first() {
        if input.ends_with(".tbin") {
            (None, Some(load_tbin(input)?))
        } else {
            let source =
                fs::read_to_string(input).map_err(|e| format!("cannot read {input}: {e}"))?;
            let result = assemble(&source).map_err(|e| format!("assembly error: {e}"))?;
            (Some(source), Some(result.words))
        }
    } else {
        (None, None)
    };

    gui::run_debugger(source, words).map_err(|e| format!("GUI error: {e}"))
}

fn dump_registers(cpu: &Cpu) {
    let names = [
        "R0/ZERO", "R1/RA", "R2/SP", "R3/FP",
        "R4", "R5", "R6", "R7",
        "R8", "R9", "R10", "R11",
        "R12", "R13", "R14", "R15",
        "R16", "R17", "R18", "R19",
        "R20", "R21", "R22", "R23",
        "R24", "R25", "R26/GP",
    ];

    eprintln!("--- Registers ---");
    for (i, name) in names.iter().enumerate() {
        let val = cpu.read_reg(i as u8);
        let v = val.to_i64();
        if v != 0 {
            eprintln!("  {name:<8} = {v:>12} ({val})");
        }
    }
    eprintln!("  PC       = {}", cpu.pc.to_i64());
    eprintln!("  Cond     = {:?}", cpu.condition);
    eprintln!("  Overflow = {:?}", cpu.overflow);
    eprintln!("  Cycles   = {}", cpu.cycle_count);
}
