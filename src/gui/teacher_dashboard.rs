use crate::{Message, db::User, gui::sidebar::sidebar};
use iced::{
    Element, Length, Padding,
    widget::{Button, Column, PickList, Space, column, container, row, text},
};
use std::num::NonZeroU32;

#[derive(Debug, Clone, PartialEq)]
pub struct GroupInfo {
    pub id: i32,
    pub name: String,
}

impl std::fmt::Display for GroupInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DisciplineInfo {
    pub id: i32,
    pub name: String,
    pub group_name: String,
    pub control_type: ControlForm,
}

impl std::fmt::Display for DisciplineInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.name, self.group_name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudentGrade {
    pub student_id: i32,
    pub full_name: String,
    pub current_grade: String,
}

pub struct TeacherDashboard {
    groups: Vec<GroupInfo>,
    selected_group: Option<GroupInfo>,
    disciplines: Vec<DisciplineInfo>,
    selected_discipline: Option<DisciplineInfo>,
    students: Vec<StudentGrade>,
    loading: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ControlForm {
    Exam,
    Credit,
}

impl TeacherDashboard {
    pub fn new() -> Self {
        let mut dashboard = Self {
            groups: Vec::new(),
            selected_group: None,
            disciplines: Vec::new(),
            selected_discipline: None,
            students: Vec::new(),
            loading: false,
        };
        dashboard.load_groups();
        dashboard.load_disciplines();
        dashboard
    }

    fn load_groups(&mut self) {
        // TODO: загрузить из БД
        self.groups = vec![
            GroupInfo {
                id: 1,
                name: "1923".to_string(),
            },
            GroupInfo {
                id: 2,
                name: "1234".to_string(),
            },
        ];
    }

    fn load_disciplines(&mut self) {
        // TODO: загрузить из БД
        self.disciplines = vec![
            DisciplineInfo {
                id: 1,
                name: "Математика".to_string(),
                group_name: "ИВТ-31".to_string(),
                control_type: ControlForm::Exam,
            },
            DisciplineInfo {
                id: 2,
                name: "Физика".to_string(),
                group_name: "ИВТ-31".to_string(),
                control_type: ControlForm::Exam,
            },
            DisciplineInfo {
                id: 3,
                name: "Программирование".to_string(),
                group_name: "ИВТ-31".to_string(),
                control_type: ControlForm::Credit,
            },
            DisciplineInfo {
                id: 4,
                name: "Базы данных".to_string(),
                group_name: "ИВТ-32".to_string(),
                control_type: ControlForm::Exam,
            },
        ];
    }

    fn load_students(&mut self, _group: &GroupInfo, _discipline: &DisciplineInfo) {
        // TODO: загрузить из БД
        self.students = vec![
            StudentGrade {
                student_id: 1,
                full_name: "Иванов Иван Иванович".to_string(),
                current_grade: "4".to_string(),
            },
            StudentGrade {
                student_id: 2,
                full_name: "Петрова Анна Сергеевна".to_string(),
                current_grade: "5".to_string(),
            },
            StudentGrade {
                student_id: 3,
                full_name: "Сидоров Владимир Петрович".to_string(),
                current_grade: "зачтено".to_string(),
            },
            StudentGrade {
                student_id: 4,
                full_name: "Кузнецова Елена Дмитриевна".to_string(),
                current_grade: "—".to_string(),
            },
        ];
    }

    pub fn select_group(&mut self, group: GroupInfo) {
        self.selected_group = Some(group.clone());
        let discipline = self.selected_discipline.clone();
        if let Some(discipline) = discipline {
            self.load_students(&group, &discipline);
        } else {
            self.students.clear();
        }
    }

    pub fn select_discipline(&mut self, discipline: DisciplineInfo) {
        self.selected_discipline = Some(discipline.clone());
        let group = self.selected_group.clone();
        if let Some(group) = group {
            self.load_students(&group, &discipline);
        } else {
            self.students.clear();
        }
    }

    pub fn save_grade(&mut self, student_id: i32, new_grade: String) {
        if let Some(student) = self
            .students
            .iter_mut()
            .find(|s| s.student_id == student_id)
        {
            if new_grade.is_empty() {
                return;
            }
            // TODO: сохранить в БД
            println!(
                "Сохранение оценки '{}' для студента {} по дисциплине {:?}",
                new_grade,
                student.full_name,
                self.selected_discipline.as_ref().map(|d| &d.name)
            );
            student.current_grade = new_grade;
        }
    }

    pub fn view(&self, user: &User) -> Element<'_, Message> {
        let header_row = row![
            text(format!("Добро пожаловать, {}!", user.login)).size(20),
            Space::new().width(Length::Fill),
            Button::new("Выйти").on_press(Message::Logout),
        ]
        .padding(10);

        let group_pick = PickList::new(
            self.groups.as_slice(),
            self.selected_group.as_ref(),
            Message::TeacherSelectGroup,
        )
        .placeholder("Выберите группу")
        .width(Length::Fixed(200.0));

        let discipline_pick = PickList::new(
            self.disciplines.as_slice(),
            self.selected_discipline.as_ref(),
            Message::TeacherSelectDiscipline,
        )
        .placeholder("Выберите дисциплину")
        .width(Length::Fixed(300.0));

        let table: Element<Message> = if let (Some(group), Some(discipline)) =
            (&self.selected_group, &self.selected_discipline)
        {
            if self.students.is_empty() {
                container(text("Нет студентов в этой группе")).into()
            } else {
                let grade_options: &'static [&'static str] = match discipline.control_type {
                    ControlForm::Credit => &["Зачтено", "Не зачтено"],
                    ControlForm::Exam => &[
                        "Отлично",
                        "Хорошо",
                        "Удовлетворительно",
                        "Неудовлетворительно",
                    ],
                };

                let header = row![
                    text("Студент").width(Length::FillPortion(4)),
                    text("Текущая оценка").width(Length::FillPortion(2)),
                    text("Новая оценка").width(Length::FillPortion(2)),
                ]
                .spacing(10)
                .padding(5);

                let mut rows = Column::new().push(header);
                for student in &self.students {
                    let selected = grade_options
                        .iter()
                        .find(|&&opt| opt == student.current_grade.as_str())
                        .copied();

                    let pick_list =
                        PickList::new(grade_options, selected, move |grade: &'static str| {
                            Message::TeacherSaveGrade(student.student_id, grade.to_string())
                        })
                        .placeholder("Выберите оценку")
                        .width(Length::Fill);

                    let row_content = row![
                        text(&student.full_name).width(Length::FillPortion(4)),
                        text(&student.current_grade).width(Length::FillPortion(2)),
                        pick_list.width(Length::FillPortion(2)),
                    ]
                    .spacing(10)
                    .padding(5);

                    rows = rows.push(row_content);
                }

                container(rows).into()
            }
        } else {
            container(text("Выберите группу и дисциплину")).into()
        };

        let sidebar = sidebar(NonZeroU32::new(user.role.id as u32).unwrap());

        let content = column![row![group_pick, discipline_pick], table].spacing(20);

        container(row![
            sidebar,
            column![header_row, content]
                .spacing(15)
                .padding(Padding::from([0, 10])),
        ])
        .into()
    }
}

