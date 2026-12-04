use crate::builder::with;
use crate::parsing::handle_parser_error;
use memmap2::Mmap;
use nom_parse_trait::ParseFrom;
use num_format::{Locale, ToFormattedString};
use std::env;
use std::fs::File;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const FORMAT: Locale = Locale::en;

pub fn format_time(instant: Instant) -> String {
    instant.elapsed().as_micros().to_formatted_string(&FORMAT)
}

pub fn parse_input<Input>(input_file: Option<&PathBuf>) -> Input
where
    Input: for<'a> ParseFrom<&'a [u8]>,
{
    let path = input_file.map(|path| path.clone()).unwrap_or_else(|| {
        let exec_path = env::current_exe().expect("Expected at least the name of the executable");
        let file_name = exec_path.file_prefix().expect("No file name for the executable");
        with(PathBuf::new(), |path| {
            path.push("input");
            path.push(format!("{}.txt", file_name.display()));
        })
    });

    println!("Executing on {}", path.display());

    let file = File::open(path).expect("Could not open input file");
    let contents = unsafe { Mmap::map(&file).expect("Could not read input file") };

    let parse_file_start_time = Instant::now();
    let input: Input = handle_parser_error(&contents);

    println!(
        " ├── Input parsed \x1b[3min {}µs\x1b[0m",
        format_time(parse_file_start_time)
    );

    input
}

/// Arguments for the day's solution
#[derive(clap::Parser)]
#[command(version, about, long_about = "")]
pub struct ProgramArguments {
    /// Benchmark the solution
    #[arg(short, long, default_value_t = false)]
    pub benchmark: bool,

    /// Input file
    pub input: Option<PathBuf>,
}

pub fn day_benchmark<F>(name: &str, f: F)
where
    F: Fn(),
{
    println!(" ├── Benchmarking {}...", name);
    run_for(4, Duration::from_millis(250), 100, &f);
    let mut times = run_for(12, Duration::from_secs(4), 100_000, &f);

    // Average time over middle iterations, excluding the first and last iterations
    times.sort();
    let skip = times.len() / 12;
    let counting_times = &times[skip..times.len() - skip];
    let average_time = counting_times.iter().sum::<Duration>() / counting_times.len() as u32;

    println!(
        " │    └── average time: {}µs ({}µs..{}µs, {} executions)",
        average_time.as_micros().to_formatted_string(&FORMAT),
        counting_times[0].as_micros().to_formatted_string(&FORMAT),
        counting_times[counting_times.len() - 1]
            .as_micros()
            .to_formatted_string(&FORMAT),
        times.len(),
    );
}

fn run_for<F>(min_times: usize, min_duration: Duration, max_times: usize, f: F) -> Vec<Duration>
where
    F: Fn(),
{
    let mut times: Vec<Duration> = Vec::with_capacity(max_times);
    let mut total_duration = Duration::default();

    while times.len() < min_times || (times.len() < max_times && total_duration < min_duration) {
        let start_time = Instant::now();
        f();
        let elapsed = start_time.elapsed();
        total_duration += elapsed;
        times.push(elapsed);
    }

    times
}
