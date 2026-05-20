use crate::Message;
use iced::{
    Element, Length, Padding,
    widget::{Button, Space, column, container, text},
};
use std::num::NonZeroU32;

pub fn sidebar<'a>(role_id: NonZeroU32) -> Element<'a, Message> {
    container(
        column![
            Space::new().height(Length::Fixed(32.0)),
            Button::new(
                container(text("Главная"))
                    .center_x(Length::Fill)
                    .width(Length::Fill)
            )
            .on_press(Message::ShowMain(role_id))
            .width(Length::Fill),
            Button::new(
                container(text("Профиль"))
                    .center_x(Length::Fill)
                    .width(Length::Fill)
            )
            .on_press(Message::ShowProfile)
            .width(Length::Fill),
            Button::new(
                container(text("Оценки"))
                    .center_x(Length::Fill)
                    .width(Length::Fill)
            )
            .on_press(Message::ShowGrades)
            .width(Length::Fill),
            Button::new(
                container(text("О программе"))
                    .center_x(Length::Fill)
                    .width(Length::Fill)
            )
            .width(Length::Fill),
            text("version 1.0"),
        ]
        .spacing(5),
    )
    .padding(Padding::from([0, 10]))
    .width(Length::Fixed(200.0))
    .into()
}
