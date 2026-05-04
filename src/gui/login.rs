use crate::db::models::User;
use crate::db::queries::authenticate;
use iced::{
    Alignment, Element, Length, Task,
    widget::{TextInput, button, column, container, text},
};
use sqlx::PgPool;

#[derive(Debug, Clone)]
pub enum LoginMessage {
    LoginChanged(String),
    PasswordChanged(String),
    Submit,
    AuthResult(Result<User, String>),
}

pub struct LoginScreen {
    login: String,
    password: String,
    error: Option<String>,
    loading: bool,
}

impl LoginScreen {
    pub fn new() -> Self {
        Self {
            login: String::new(),
            password: String::new(),
            error: None,
            loading: false,
        }
    }

    pub fn reset(&mut self) {
        self.login.clear();
        self.password.clear();
        self.error = None;
        self.loading = false;
    }

    pub fn view(&self) -> Element<'_, LoginMessage> {
        let login_input = TextInput::new("Логин", &self.login)
            .on_input(LoginMessage::LoginChanged)
            .padding(10);
        let password_input = TextInput::new("Пароль", &self.password)
            .on_input(LoginMessage::PasswordChanged)
            .secure(true)
            .padding(10);
        let submit_btn = button(text("Войти"))
            .on_press(LoginMessage::Submit)
            .padding(10);
        let error_text = if let Some(err) = &self.error {
            text(err)
                .size(14)
                .color(iced::Color::from_rgb(1.0, 0.0, 0.0))
        } else {
            text("")
        };
        let content = column![login_input, password_input, submit_btn, error_text]
            .spacing(10)
            .align_x(Alignment::Center)
            .width(Length::Fixed(300.0));

        container(content)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    pub fn update(&mut self, message: LoginMessage, pool: &PgPool) -> Task<LoginMessage> {
        match message {
            LoginMessage::LoginChanged(val) => {
                self.login = val;
                Task::none()
            }
            LoginMessage::PasswordChanged(val) => {
                self.password = val;
                Task::none()
            }
            LoginMessage::Submit => {
                let login = self.login.clone();
                let password = self.password.clone();
                let pool = pool.clone(); // клонируем для async блока
                Task::perform(
                    async move { authenticate(&pool, &login, &password).await },
                    |res| match res {
                        Ok(Some(user)) => LoginMessage::AuthResult(Ok(user)),
                        Ok(None) => {
                            LoginMessage::AuthResult(Err("Неверный логин или пароль".into()))
                        }
                        Err(e) => LoginMessage::AuthResult(Err(format!("Ошибка БД: {}", e))),
                    },
                )
            }
            LoginMessage::AuthResult(result) => {
                self.loading = false;
                match result {
                    Ok(user) => {
                        // сообщение наверх
                        Task::perform(async {}, |_| LoginMessage::AuthResult(Ok(user)))
                        // правильнее использовать событие родителя, но для простоты вызовем колбэк
                    }
                    Err(e) => {
                        self.error = Some(e);
                        Task::none()
                    }
                }
            }
        }
    }
}
