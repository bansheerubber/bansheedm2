use iced::{
	font::{Family, Stretch, Style, Weight},
	theme, Color, Font,
};

mod greetd;
mod style;
mod window;

fn main() {
	iced::application(
		window::Window::new,
		window::Window::update,
		window::Window::view,
	)
	.font(include_bytes!("../fonts/NotoSans-Regular.ttf"))
	.default_font(Font {
		family: Family::Name("Noto Sans"),
		weight: Weight::Medium,
		stretch: Stretch::Normal,
		style: Style::Normal,
	})
	.window_size((300.0, 75.0))
	.scale_factor(|_| 2.0)
	.decorations(false)
	.resizable(false)
	.antialiasing(false)
	.transparent(true)
	.style(|_, _| theme::Style {
		background_color: Color::TRANSPARENT,
		text_color: style::DISABLED_TEXT_COLOR,
	})
	.title("bansheedm2")
	.run()
	.expect("Could not open bansheefinder3");
}
