use iced::{
	widget::{self, column, container, operation::focus, text, text_input},
	Border, Color, Element, Length, Padding, Shadow, Task,
};
use std::process::Command;

use crate::{
	greetd::Greetd,
	style::{
		DARK_PURPLE, DISABLED_TEXT_COLOR, LIGHT_PURPLE, RED_COLOR, SELECTED_TEXT_COLOR, TEXT_COLOR,
	},
};

#[derive(Clone)]
pub enum Message {
	Submit,
	Typed(String),
}

pub struct Window {
	error: Option<String>,
	greetd: Greetd,
	password: String,
	password_id: widget::Id,
}

impl Window {
	pub fn new() -> (Self, Task<Message>) {
		let password_id = widget::Id::unique();

		(
			Self {
				error: None,
				greetd: Greetd::new(),
				password: String::new(),
				password_id: password_id.clone(),
			},
			focus(password_id),
		)
	}

	pub fn update(&mut self, message: Message) -> Task<Message> {
		match message {
			Message::Submit => {
				if let Ok(success) = self.greetd.try_login(&self.password) {
					if success {
						let _ = Command::new("killall").arg("sway").output();
						std::process::exit(0);
					} else {
						self.error = Some("incorrect password".into());
					}
				} else {
					self.error = Some("encountered error".into());
				}

				self.password = String::new();
			}
			Message::Typed(new_password) => {
				self.password = new_password;
			}
		}

		Task::none()
	}

	pub fn view(&self) -> Element<'_, Message> {
		container(column![
			text_input("password", &self.password)
				.id(self.password_id.clone())
				.size(15)
				.on_input(Message::Typed)
				.on_submit(Message::Submit)
				.padding(7)
				.secure(true)
				.style(|_, _| {
					text_input::Style {
						background: DARK_PURPLE.into(),
						border: Border::default(),
						icon: Color::BLACK,
						placeholder: DISABLED_TEXT_COLOR,
						value: TEXT_COLOR,
						selection: SELECTED_TEXT_COLOR,
					}
				}),
			if let Some(error) = self.error.as_ref() {
				Some(
					container(text!("{error}").size(10))
						.style(|_| container::Style {
							text_color: Some(RED_COLOR),
							background: Some(DARK_PURPLE.into()),
							border: Border::default(),
							shadow: Shadow::default(),
							snap: false,
						})
						.width(Length::Fill)
						.padding(Padding::default().left(3).right(3).bottom(3)),
				)
			} else {
				None
			}
		])
		.width(Length::Fill)
		.height(if self.error.is_some() {
			Length::Shrink
		} else {
			Length::Fixed(35.0)
		})
		.padding(1)
		.style(|_| container::Style {
			text_color: Some(DISABLED_TEXT_COLOR),
			background: Some(DARK_PURPLE.into()),
			border: Border::default().width(1.0).color(LIGHT_PURPLE),
			shadow: Shadow::default(),
			snap: false,
		})
		.into()
	}
}
