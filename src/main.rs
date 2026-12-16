use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

#[derive(Default)]
struct MyMeter {
    window: Option<Window>,
}

impl ApplicationHandler for MyMeter 
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
    println!("RESUMED: creating window...");

    let window = event_loop
        .create_window(
            Window::default_attributes()
                .with_title("mymeter")
                .with_inner_size(winit::dpi::LogicalSize::new(800, 600))
                .with_visible(true),
        )
        .unwrap();

    println!("window is trying to come to life!");
    println!("Visible: {}", window.is_visible().unwrap_or(false));
    println!("Size: {:?}", window.inner_size());
    println!("Position: {:?}", window.outer_position());

    self.window = Some(window);

    self.window.as_ref().unwrap().request_redraw();
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = MyMeter::default();
    event_loop.run_app(&mut app).unwrap();
}
