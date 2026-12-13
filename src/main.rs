use nannou::prelude::*;
use std::fs;
use std::time::Instant;

struct Model {
    cpu: f32,
    ram: f32,
    prev_idle: u64,
    prev_total: u64,
    last_update: Instant,
}

fn read_cpu_times() -> (u64, u64) {
    let data = fs::read_to_string("/proc/stat").unwrap();
    let line = data.lines().next().unwrap();
    let fields: Vec<&str> = line.split_whitespace().collect();
    let idle = fields[4].parse::<u64>().unwrap();
    let total: u64 = fields[1..].iter().map(|s| s.parse::<u64>().unwrap()).sum();
    (idle, total)
}

fn read_ram() -> f32 {
    let data = fs::read_to_string("/proc/meminfo").unwrap();
    let mut mem_total = 0.0f32;
    let mut mem_avail = 0.0f32;
    for line in data.lines() {
        if line.starts_with("MemTotal:") {
            mem_total = line.split_whitespace().nth(1).unwrap().parse().unwrap();
        } else if line.starts_with("MemAvailable:") {
            mem_avail = line.split_whitespace().nth(1).unwrap().parse().unwrap();
        }
    }
    1.0 - (mem_avail / mem_total)
}

fn main() {
    nannou::app(model)
        .update(update)
        .simple_window(view)
        .run();
}

fn model(_app: &App) -> Model {
    let (idle, total) = read_cpu_times();
    Model {
        cpu: 0.0,
        ram: 0.0,
        prev_idle: idle,
        prev_total: total,
        last_update: Instant::now(),
    }
}

fn update(_app: &App, model: &mut Model) {
    if model.last_update.elapsed().as_secs_f32() < 1.0 {
        return;
    }
    model.last_update = Instant::now();

    let (idle, total) = read_cpu_times();
    let idle_delta = idle - model.prev_idle;
    let total_delta = total - model.prev_total;
    if total_delta > 0 {
        model.cpu = 1.0 - (idle_delta as f32 / total_delta as f32);
    }
    model.prev_idle = idle;
    model.prev_total = total;
    model.ram = read_ram();
}

fn view(app: &App, model: &Model, _window: Entity) {
    let draw = app.draw();
    draw.background().color(Color::srgba(0.1, 0.1, 0.1, 1.0));
    draw.rect()
        .x_y(-100.0, 20.0)
        .w(200.0 * model.cpu)
        .h(20.0)
        .color(Color::srgba(0.2, 0.9, 0.5, 1.0));
    draw.rect()
        .x_y(-100.0, -20.0)
        .w(200.0 * model.ram)
        .h(20.0)
        .color(Color::srgba(0.4, 0.5, 0.9, 1.0));
}
