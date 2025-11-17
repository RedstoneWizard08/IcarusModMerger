use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use indicatif_log_bridge::LogWrapper;
use log::LevelFilter;
use owo_colors::OwoColorize;

pub fn setup_logging() -> MultiProgress {
    let logger = pretty_env_logger::formatted_builder()
        .filter_level(LevelFilter::Info)
        .build();

    let level = logger.filter();
    let multi = MultiProgress::new();

    LogWrapper::new(multi.clone(), logger).try_init().unwrap();
    log::set_max_level(level);

    multi
}

pub fn progress_style() -> ProgressStyle {
    ProgressStyle::with_template(&format!(
        "[{{bar:60.cyan/blue}}] {} {}",
        "[{pos}/{len}]".bright_blue(),
        "{msg}".bright_green()
    ))
    .unwrap()
    .progress_chars("=> ")
}

pub fn progress_style_spin() -> ProgressStyle {
    ProgressStyle::with_template(&format!(
        "{{spinner:.cyan/blue}} {} {}",
        "[{pos}/{len}]".bright_blue(),
        "{msg}".bright_green()
    ))
    .unwrap()
    .progress_chars("=> ")
}

pub fn bar(mp: &MultiProgress, size: usize, name: impl AsRef<str>) -> ProgressBar {
    mp.insert_from_back(
        0,
        ProgressBar::new(size as u64)
            .with_style(progress_style())
            .with_message(name.as_ref().to_string()),
    )
}

pub fn spin(mp: &MultiProgress, name: impl AsRef<str>) -> ProgressBar {
    mp.insert_from_back(
        0,
        ProgressBar::new_spinner()
            .with_style(progress_style_spin())
            .with_message(name.as_ref().to_string()),
    )
}
