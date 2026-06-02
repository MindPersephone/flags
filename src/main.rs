use std::io::stdout;
use std::io::Stdout;

use clap::builder::ValueParser;
use clap::Arg;
use clap::Command;
use crossterm::style;
use crossterm::style::Color;
use crossterm::style::PrintStyledContent;
use crossterm::style::Stylize;
use crossterm::terminal;
use crossterm::QueueableCommand;
use rand::distributions::Alphanumeric;
use rand::Rng;
use thiserror::Error;

mod image;

#[derive(Error, Debug)]
pub enum Error {
    #[error("console display error!")]
    ConsoleError {
        #[from]
        source: crossterm::ErrorKind,
    },
}

struct Terminal {
    pub target: Stdout,
    pub width: usize,
    pub height: usize,
}

fn main() {
    let matches = Command::new("shape_tool")
        .arg(
            Arg::new("flag")
                .required(false)
                .value_name("flag")
                .short('f')
                .long("flag")
                .help("Name of the flag to generate")
                .value_parser(ValueParser::from(vec!["trans", "pride", "progress"]))
                .default_value("trans"),
        )
        .get_matches();

    let mut t = match setup_terminal() {
        Ok(r) => r,
        Err(e) => {
            println!("Error: {:?}", e);
            return;
        }
    };

    if let Err(e) = match matches
        .get_one::<String>("flag")
        .unwrap_or(&"trans".to_string())
        .as_str()
    {
        "pride" => pride_flag(&mut t),
        "trans" => trans_flag(&mut t),
        "progress" => progress_flag(&mut t),
        _ => {
            println!("unknown flag");
            return;
        }
    } {
        println!("Error: {:?}", e);
    }
}

fn setup_terminal() -> Result<Terminal, Error> {
    let term_size = terminal::size()?;

    Ok(Terminal {
        target: stdout(),
        width: term_size.0 as usize,
        height: term_size.1 as usize,
    })
}

fn trans_flag(t: &mut Terminal) -> Result<(), Error> {
    let band_rows = t.height / 5;

    render_band(Color::Blue, band_rows, t)?;
    render_band(Color::Magenta, band_rows, t)?;
    render_band(Color::White, band_rows, t)?;
    render_band(Color::Magenta, band_rows, t)?;
    render_band(Color::Blue, band_rows, t)?;

    Ok(())
}

fn pride_flag(t: &mut Terminal) -> Result<(), Error> {
    let band_rows = t.height / 7;

    render_band(Color::Black, band_rows, t)?;
    render_band(Color::AnsiValue(22), band_rows, t)?; // dark green (should be brown but the browns available suck)
    render_band(Color::Red, band_rows, t)?;
    render_band(Color::AnsiValue(172), band_rows, t)?; // orange
    render_band(Color::Yellow, band_rows, t)?;
    render_band(Color::Green, band_rows, t)?;
    render_band(Color::Blue, band_rows, t)?;
    render_band(Color::AnsiValue(55), band_rows, t)?; // purple

    Ok(())
}

fn progress_flag(t: &mut Terminal) -> Result<(), Error> {
    let mid_row = t.height / 2;

    for i in 0..mid_row {
        for s in dynamic_diagonal_stripes(i, mid_row).iter() {
            t.target.queue(s)?;
        }

        for s in diagonal_stripes().iter() {
            t.target.queue(s)?;
        }

        let count = (i * 2) + 12;
        let row_colour = horizontal_stripe_colour(i, t.height);
        t.target.queue(style::PrintStyledContent(
            random_string(t.width - count).with(row_colour).on_black(),
        ))?;

        t.target
            .queue(style::PrintStyledContent("\n".with(Color::Blue).on_black()))?;
    }

    for i in (0..mid_row).rev() {
        for s in dynamic_diagonal_stripes(i, mid_row).iter() {
            t.target.queue(s)?;
        }

        for s in diagonal_stripes().iter() {
            t.target.queue(s)?;
        }

        let count = (i * 2) + 12;
        let row_colour = horizontal_stripe_colour((mid_row - i) + mid_row, t.height);
        t.target.queue(style::PrintStyledContent(
            random_string(t.width - count).with(row_colour).on_black(),
        ))?;

        t.target
            .queue(style::PrintStyledContent("\n".with(Color::Blue).on_black()))?;
    }

    Ok(())
}

/// work out the colour for the horizontal bits after the triangle
fn horizontal_stripe_colour(row: usize, max_rows: usize) -> Color {
    match row / (max_rows / 6) {
        0 => Color::Red,
        1 => Color::AnsiValue(172), // Orange
        2 => Color::Yellow,
        3 => Color::Green,
        4 => Color::Blue,
        5 => Color::AnsiValue(55), // Purple
        6 => Color::AnsiValue(55), // Purple
        i => panic!("invalid row {} value {} max {}", row, i, max_rows),
    }
}

/// create the print commands for the four fixed bands
fn diagonal_stripes() -> Vec<PrintStyledContent<String>> {
    vec![
        Color::AnsiValue(13), // fuchsia,
        Color::AnsiValue(75), // Light blue
        Color::AnsiValue(22), // dark green (should be brown but the browns available suck)
        Color::Black,
    ]
    .iter()
    .map(|c| style::PrintStyledContent(random_string(3).with(*c).on_black()))
    .collect()
}

/// Create the white band and the yellow triangle
fn dynamic_diagonal_stripes(row: usize, row_max: usize) -> Vec<PrintStyledContent<String>> {
    let mut result = Vec::new();

    match row {
        0 => {}
        1 => result.push(style::PrintStyledContent(
            random_string(2).with(Color::White).on_black(),
        )),

        _ => {
            result.append(&mut render_yellow_with_circle(row, row_max));

            result.push(style::PrintStyledContent(
                random_string(3).with(Color::White).on_black(),
            ));
        }
    }

    result
}

fn render_yellow_with_circle(row: usize, row_max: usize) -> Vec<PrintStyledContent<String>> {
    let diameter = (row_max - 3) * 2 / 3;
    let row_length = (row * 2) - 3;

    let mut result = Vec::new();
    if row == row_max - diameter / 2 {
        let row_diameter = row_length - diameter * 2 - 2;
        result.push(style::PrintStyledContent(
            random_string(diameter + (diameter - row_diameter) / 2)
                .with(Color::Yellow)
                .on_black(),
        ));
        result.push(style::PrintStyledContent(
            random_string(row_diameter + 2).with(Color::Blue).on_black(),
        ));
        result.push(style::PrintStyledContent(
            random_string(diameter - (diameter - row_diameter) / 2)
                .with(Color::Yellow)
                .on_black(),
        ));
    } else if row > row_max - diameter / 2 {
        let row_diameter = row_length - diameter * 2 - 2;
        result.push(style::PrintStyledContent(
            random_string(diameter + (diameter - row_diameter) / 2)
                .with(Color::Yellow)
                .on_black(),
        ));
        // draw circle
        result.push(style::PrintStyledContent(
            random_string(1).with(Color::Blue).on_black(),
        ));
        result.push(style::PrintStyledContent(
            random_string(row_diameter).with(Color::Yellow).on_black(),
        ));
        result.push(style::PrintStyledContent(
            random_string(1).with(Color::Blue).on_black(),
        ));
        result.push(style::PrintStyledContent(
            random_string(diameter - (diameter - row_diameter) / 2)
                .with(Color::Yellow)
                .on_black(),
        ));
    } else {
        result.push(style::PrintStyledContent(
            random_string(row_length).with(Color::Yellow).on_black(),
        ));
    }

    result
}

/// Enqueue commands to create a full screen width coloured band
fn render_band(colour: Color, rows: usize, t: &mut Terminal) -> Result<(), Error> {
    for _ in 0..rows {
        let text = random_string(t.width);
        t.target
            .queue(style::PrintStyledContent(text.with(colour).on_black()))?;
        t.target
            .queue(style::PrintStyledContent("\n".with(colour).on_black()))?;
    }

    Ok(())
}

/// Generate a random alphanumeric string of the defined length
fn random_string(length: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}
