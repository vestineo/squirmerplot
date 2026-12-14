use plotters::prelude::*;
use std::fs::File;
use std::io::{BufRead, BufReader};

const OUT_FILE_NAME: &str = "3d-plot2.gif";
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = "input.txt";

    let mut rho1: u32 = 0;
    let mut rho2: u32 = 0;

    for line in BufReader::new(File::open(input)?).lines() {
        let line = line?;
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() == 2 {
            let key = parts[0];
            let value: u32 = parts[1].parse().unwrap_or(0);

            match key {
                "rho1" => rho1 = value,
                "rho2" => rho2 = value,
                _ => {} // Ignore other cases
            }
        }
    }
    let lx = 100.0;
    let ly = 100.0;
    let number_particles = ((rho1 + rho2) * 100 * 50) as usize;

    let root = BitMapBackend::gif(OUT_FILE_NAME, (1600, 1600), 30)?.into_drawing_area();

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b' ')
        .from_reader(File::open("particles.txt")?);

    loop {
        if reader.is_done() {
            break;
        }

        root.fill(&WHITE)?;

        let mut chart =
            ChartBuilder::on(&root).build_cartesian_2d(-10.0..(lx + 10.0), -10.0..(ly + 10.0))?;

        chart.draw_series(
            reader
                .records()
                // .skip(i * number_particles)
                .take(number_particles)
                .map(|result| {
                    let record = result.unwrap();
                    let id: u32 = record[2].parse().unwrap();
                    let x: f64 = record[3].parse().unwrap();
                    let y: f64 = record[4].parse().unwrap();
                    let color = if id == 0 { RED.filled() } else { BLUE.filled() };
                    Circle::new((x, y), 2, color)
                }),
        )?;
        // println!("{i}");
        root.present()?;
    }

    root.present().expect("Unable to write result to file, please make sure 'plotters-doc-data' dir exists under current dir");
    println!("Result has been saved to {}", OUT_FILE_NAME);

    Ok(())
}
