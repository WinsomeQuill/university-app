use crate::{Message, db::User, gui::sidebar::sidebar};
use iced::{
    Alignment, Border, Color, Element, Length, Padding,
    border::Radius,
    widget::{
        Button, Column, Row, Space,
        button::{Status, Style},
        column, container, row, text,
    },
};
use std::num::NonZeroU32;

#[derive(Debug, Clone)]
pub struct GradeItem {
    pub discipline_name: String,
    pub grade: String,
    pub semester: i32,
    pub date: String,
    // Дополнительные поля для деталей (позже из БД)
    pub teacher_name: Option<String>,
    pub control_type: Option<String>, // "экзамен", "контрольная", "лабораторная"
    pub comment: Option<String>,
    pub datetime_issued: Option<String>,
}

#[derive(Debug, Clone)]
pub enum StudentView {
    GradesList,
    GradeDetail(GradeItem),
}

pub struct StudentDashboard {
    all_grades: Vec<GradeItem>, // все оценки
    current_page: usize,
    page_size: usize,
    current_view: StudentView,
}

impl StudentDashboard {
    pub fn new() -> Self {
        let mut dashboard = Self {
            all_grades: Vec::new(),
            current_page: 0,
            page_size: 10,
            current_view: StudentView::GradesList,
        };
        dashboard.all_grades = dashboard.load_grades(1);
        dashboard
    }

    pub fn load_grades(&self, student_id: i32) -> Vec<GradeItem> {
        // Генерируем 20 тестовых оценок с дополнительными полями
        let mut grades = Vec::new();
        let disciplines = [
            "Математика",
            "Физика",
            "Программирование",
            "Базы данных",
            "Web-технологии",
        ];
        let grades_list = [
            "5",
            "отлично",
            "4",
            "хорошо",
            "3",
            "удовлетворительно",
            "зачтено",
        ];
        let teachers = [
            "Проф. Иванов И.И.",
            "Доц. Петрова А.С.",
            "Ст. преп. Сидоров В.П.",
        ];
        let control_types = [
            "экзамен",
            "зачёт",
            "курсовая",
            "лабораторная",
            "контрольная",
        ];

        for i in 1..=20 {
            let disc = disciplines[i % disciplines.len()];
            let grade = grades_list[i % grades_list.len()];
            let semester = ((i % 4) + 1) as i32;
            let date = format!("2024-{:02}-{:02}", (i % 12) + 1, (i % 28) + 1);
            let teacher = teachers[i % teachers.len()].to_string();
            let ctrl_type = control_types[i % control_types.len()].to_string();
            let comment = if i % 3 == 0 {
                "Хорошая работа".to_string()
            } else {
                String::new()
            };
            let datetime_issued = format!("{} 14:30:00", date);

            grades.push(GradeItem {
                discipline_name: disc.to_string(),
                grade: grade.to_string(),
                semester,
                date: date.clone(),
                teacher_name: Some(teacher),
                control_type: Some(ctrl_type),
                comment: Some(comment),
                datetime_issued: Some(datetime_issued),
            });
        }
        grades
    }

    pub fn select_grade(&mut self, index: usize) {
        if let Some(grade) = self.all_grades.get(index) {
            self.current_view = StudentView::GradeDetail(grade.clone());
        }
    }

    pub fn go_back(&mut self) {
        self.current_view = StudentView::GradesList;
    }

    pub fn next_page(&mut self) {
        let max_page = self.all_grades.len().saturating_sub(1) / self.page_size;
        if self.current_page < max_page {
            self.current_page += 1;
        }
    }

    pub fn prev_page(&mut self) {
        if self.current_page > 0 {
            self.current_page -= 1;
        }
    }

    pub fn view(&self, user: &User) -> Element<'_, Message> {
        match &self.current_view {
            StudentView::GradesList => self.view_grades_list(user),
            StudentView::GradeDetail(grade) => self.view_grade_detail(user, grade),
        }
    }

    fn view_grades_list(&self, user: &User) -> Element<'_, Message> {
        let header = Row::new()
            .push(text("Дисциплина").width(Length::FillPortion(3)))
            .push(text("Оценка").width(Length::FillPortion(2)))
            .push(text("Семестр").width(Length::FillPortion(1)))
            .push(text("Дата").width(Length::FillPortion(2)))
            .spacing(10)
            .padding(5);

        let start = self.current_page * self.page_size;
        let end = (start + self.page_size).min(self.all_grades.len());
        let visible_grades = &self.all_grades[start..end];

        let mut rows = Column::new().push(header);
        for (idx, grade) in visible_grades.iter().enumerate() {
            let absolute_index = start + idx;
            let row_content = Row::new()
                .push(text(&grade.discipline_name).width(Length::FillPortion(3)))
                .push(text(&grade.grade).width(Length::FillPortion(2)))
                .push(text(grade.semester.to_string()).width(Length::FillPortion(1)))
                .push(text(&grade.date).width(Length::FillPortion(2)))
                .spacing(10)
                .padding(5);

            // Кнопка на всю строку
            let grade_row = Button::new(row_content)
                .on_press(Message::SelectGrade(absolute_index))
                .style(|_theme, status| {
                    let base = Style {
                        background: Some(iced::Background::Color(Color::from_rgb(
                            0.43, 0.45, 0.49,
                        ))),
                        text_color: Color::WHITE,
                        border: Border {
                            radius: Radius::new(0.0),
                            ..Default::default()
                        },
                        ..Style::default()
                    };
                    match status {
                        Status::Hovered => Style {
                            background: Some(iced::Background::Color(Color::from_rgb(
                                0.44, 0.48, 0.56,
                            ))),
                            ..base
                        },
                        Status::Pressed => Style {
                            background: Some(iced::Background::Color(Color::from_rgb(
                                0.43, 0.47, 0.55,
                            ))),
                            ..base
                        },
                        _ => base,
                    }
                });

            rows = rows.push(grade_row);
        }

        let total_pages = self.all_grades.len().div_ceil(self.page_size);
        let page_info = text(format!(
            "Страница {} из {}",
            self.current_page + 1,
            total_pages
        ));

        let prev_btn = Button::new("Назад").on_press(Message::PrevPage);
        let next_btn = Button::new("Вперед").on_press(Message::NextPage);

        let pagination_row = row![prev_btn, page_info, next_btn]
            .spacing(10)
            .align_y(Alignment::Center);

        let logout_btn = Button::new("Выйти").on_press(Message::Logout);
        let header_row = row![
            text(format!("Добро пожаловать, {}!", user.login)).size(20),
            Space::new().width(Length::Fill),
            logout_btn,
        ]
        .padding(10);

        // FIX: Опасный as u32
        let sidebar = sidebar(NonZeroU32::new(user.role.id as u32).unwrap());

        container(row![
            sidebar,
            column![
                header_row,
                text("Ваши оценки:").size(16),
                rows,
                pagination_row,
            ]
            .spacing(15)
            .padding(Padding::from([0, 10])),
        ])
        .into()
    }

    fn view_grade_detail(&self, user: &User, grade: &GradeItem) -> Element<'_, Message> {
        let back_btn = Button::new("← Назад к списку").on_press(Message::GoBack);

        let teacher = grade.teacher_name.as_deref().unwrap_or("Не указан");
        let control = grade.control_type.as_deref().unwrap_or("Не указан");
        let datetime = grade.datetime_issued.as_deref().unwrap_or(&grade.date);
        let comment = grade.comment.as_deref().unwrap_or("Нет комментария");

        let content = column![
            back_btn,
            text("Детали оценки").size(24),
            text(format!("Дисциплина: {}", grade.discipline_name)).size(18),
            text(format!("Оценка: {}", grade.grade)).size(18),
            text(format!("Семестр: {}", grade.semester)).size(18),
            text(format!("Дата выставления: {}", datetime)).size(16),
            text(format!("Преподаватель: {}", teacher)).size(16),
            text(format!("Тип контроля: {}", control)).size(16),
            text(format!("Комментарий: {}", comment)).size(16),
        ]
        .spacing(10);

        // FIX: Опасный as u32
        let sidebar = sidebar(NonZeroU32::new(user.role.id as u32).unwrap());

        let header_row = row![
            text(format!("Добро пожаловать, студент {}!", user.login)).size(20),
            Space::new().width(Length::Fixed(10.0)),
            Button::new("Выйти").on_press(Message::Logout),
        ]
        .padding(10);

        container(row![sidebar, column![header_row, content].spacing(15),]).into()
    }
}
