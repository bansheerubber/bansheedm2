use anyhow::{Result, bail};
use greetd_ipc::{codec::SyncCodec, Request, Response};
use std::os::unix::net::UnixStream;

pub struct Greetd {
	pub stream: Option<UnixStream>,
}

impl Greetd {
	pub fn new() -> Self {
		let Ok(socket) = std::env::var("GREETD_SOCK") else {
			// panic!("Could not find GREETD_SOCK");
			return Self { stream: None };
		};

		let Ok(stream) = UnixStream::connect(socket) else {
			panic!("Could not connect to GREETD_SOCK");
		};

		Self {
			stream: Some(stream),
		}
	}

	pub fn try_login(&mut self, password: &str) -> Result<bool> {
		if self.stream.is_none() {
			bail!("error");
		}

		self.write_request(Request::CreateSession {
			username: "me".to_string(),
		})?;

		let _ = self.read_response()?;

		self.write_request(Request::PostAuthMessageResponse {
			response: Some(password.to_string()),
		})?;

		let response = self.read_response()?;
		match response {
			Response::Success => {
				self.write_request(Request::StartSession {
					cmd: vec!["/home/me/.local/scripts/setup-niri.sh".to_string()],
					env: Vec::new(),
				})?;
			}
			_ => {
				self.write_request(Request::CancelSession)?;
				let _ = self.read_response()?;
				return Ok(false);
			}
		}

		Ok(true)
	}

	pub fn read_response(&mut self) -> Result<Response> {
		Ok(Response::read_from(&mut self.stream.as_mut().unwrap())?)
	}

	pub fn write_request(&mut self, request: Request) -> Result<()> {
		request.write_to(&mut self.stream.as_mut().unwrap())?;
		Ok(())
	}
}
