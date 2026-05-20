use crate::{
    Message,
    db::{
        User,
        queries::{
            get_disciplines_by_teacher, get_groups_by_teacher,
            get_students_by_discipline_and_group, save_grade_to_db,
        },
    },
    gui::sidebar::sidebar,
};
use iced::{
    Element, Length, Padding, Task,
    widget::{Button, Column, PickList, Space, column, container, row, text},
};
use sqlx::PgPool;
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
    pub id: i64,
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
    pub student_id: i64,
    pub full_name: String,
    pub current_grade: String,
}

pub struct TeacherDashboard {
    user_id: Option<u64>,
    groups: Vec<GroupInfo>,
    selected_group: Option<GroupInfo>,
    disciplines: Vec<DisciplineInfo>,
    selected_discipline: Option<DisciplineInfo>,
    students: Vec<StudentGrade>,
    pool: PgPool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ControlForm {
    Exam,
    Credit,
    Coursework,
    Unknown,
}

impl TeacherDashboard {
    pub fn new(pool: PgPool) -> Self {
        Self {
            user_id: None,
            groups: Vec::new(),
            selected_group: None,
            disciplines: Vec::new(),
            selected_discipline: None,
            students: Vec::new(),
            pool: pool.clone(),
        }
    }

    pub fn set_teacher_id(&mut self, user_id: u64) -> Task<Message> {
        self.user_id = Some(user_id);

        let pool = self.pool.clone();
        Task::perform(
            async move {
                let groups = get_groups_by_teacher(&pool, user_id)
                    .await
                    .map_err(|e| e.to_string())?;

                let groups = groups
                    .iter()
                    .map(|x| GroupInfo {
                        id: x.group.group_id,
                        name: x.group.group_number.clone(),
                    })
                    .collect::<Vec<GroupInfo>>();

                let disciplines = get_disciplines_by_teacher(&pool, user_id)
                    .await
                    .map_err(|e| e.to_string())?;

                let disciplines = disciplines
                    .iter()
                    .map(|x| DisciplineInfo {
                        id: x.discipline.discipline_id,
                        name: x.discipline.name.clone(),
                        group_name: x.group_name.clone(),
                        control_type: match x.control_form_name.as_str() {
                            "Экзамен" => ControlForm::Exam,
                            "Зачёт" => ControlForm::Credit,
                            "Курсовая" => ControlForm::Coursework,
                            _ => ControlForm::Unknown,
                        },
                    })
                    .collect::<Vec<DisciplineInfo>>();

                Ok((groups, disciplines))
            },
            |res: Result<(Vec<GroupInfo>, Vec<DisciplineInfo>), String>| match res {
                Ok(o) => Message::TeacherDataLoaded(o),
                Err(err) => Message::Error(err),
            },
        )
    }

    pub fn set_groups(&mut self, groups: Vec<GroupInfo>) {
        self.groups = groups;
    }

    pub fn set_disciplines(&mut self, disciplines: Vec<DisciplineInfo>) {
        self.disciplines = disciplines;
    }

    pub fn set_students(&mut self, students: Vec<StudentGrade>) {
        self.students = students;
    }

    pub fn select_group(&mut self, group: GroupInfo) -> Task<Message> {
        self.selected_group = Some(group);
        if self.selected_discipline.is_some() {
            self.load_students_if_both_selected()
        } else {
            self.students.clear();
            Task::none()
        }
    }

    /// Выбрать дисциплину. Если группа уже выбрана, запускает загрузку студентов.
    pub fn select_discipline(&mut self, discipline: DisciplineInfo) -> Task<Message> {
        self.selected_discipline = Some(discipline);
        if self.selected_group.is_some() {
            self.load_students_if_both_selected()
        } else {
            self.students.clear();
            Task::none()
        }
    }

    fn load_students_if_both_selected(&self) -> Task<Message> {
        let group = match &self.selected_group {
            Some(g) => g,
            None => return Task::none(),
        };
        let discipline = match &self.selected_discipline {
            Some(d) => d,
            None => return Task::none(),
        };
        let pool = self.pool.clone();
        let group_id = group.id;
        let discipline_id = discipline.id;
        Task::perform(
            async move {
                let students_with_grades =
                    get_students_by_discipline_and_group(&pool, discipline_id, group_id)
                        .await
                        .map_err(|e| e.to_string())?;
                let student_grades: Vec<StudentGrade> = students_with_grades
                    .into_iter()
                    .map(|swg| {
                        let grade_display = if let Some(grade_name) = swg.grade_name {
                            grade_name
                        } else if let Some(score) = swg.score {
                            score.to_string()
                        } else {
                            "—".to_string()
                        };
                        let full_name = format!(
                            "{} {} {}",
                            swg.student.last_name,
                            swg.student.first_name,
                            swg.student.middle_name.unwrap_or_default()
                        );
                        StudentGrade {
                            student_id: swg.student.student_id,
                            full_name,
                            current_grade: grade_display,
                        }
                    })
                    .collect();
                Ok(student_grades)
            },
            |res: Result<Vec<StudentGrade>, String>| match res {
                Ok(grades) => Message::TeacherStudentsLoaded(grades),
                Err(e) => Message::Error(e),
            },
        )
    }

    pub fn save_grade(&mut self, student_id: i64, new_grade: String) -> Task<Message> {
        if new_grade.is_empty() {
            return Task::none();
        }
        let discipline = match &self.selected_discipline {
            Some(d) => d.clone(),
            None => return Task::none(),
        };
        let group = match &self.selected_group {
            Some(g) => g.clone(),
            None => return Task::none(),
        };
        let teacher_id = match self.user_id {
            Some(id) => id as i64,
            None => return Task::none(),
        };
        let pool = self.pool.clone();
        let discipline_id = discipline.id;
        let group_id = group.id;
        let grade = new_grade.clone();

        Task::perform(
            async move {
                // Сохраняем оценку
                save_grade_to_db(
                    &pool,
                    student_id,
                    discipline_id,
                    group_id,
                    teacher_id,
                    &grade,
                )
                .await
                .map_err(|err| err.to_string())?;

                // После сохранения загружаем обновлённый список студентов
                let students_with_grades =
                    get_students_by_discipline_and_group(&pool, discipline_id, group_id)
                        .await
                        .map_err(|e| e.to_string())?;

                let student_grades = students_with_grades
                    .into_iter()
                    .map(|swg| {
                        let grade_display = if let Some(grade_name) = swg.grade_name {
                            grade_name
                        } else if let Some(score) = swg.score {
                            score.to_string()
                        } else {
                            "—".to_string()
                        };
                        let full_name = format!(
                            "{} {} {}",
                            swg.student.last_name,
                            swg.student.first_name,
                            swg.student.middle_name.unwrap_or_default()
                        );
                        StudentGrade {
                            student_id: swg.student.student_id,
                            full_name,
                            current_grade: grade_display,
                        }
                    })
                    .collect();

                Ok(student_grades)
            },
            |res: Result<Vec<StudentGrade>, String>| match res {
                Ok(grades) => Message::TeacherStudentsLoaded(grades),
                Err(e) => Message::Error(e),
            },
        )
    }

    pub fn view_main(&self, user: &User) -> Element<'_, Message> {
        let header_row = row![
            text(format!("Добро пожаловать, {}!", user.login)).size(20),
            Space::new().width(Length::Fill),
            Button::new("Выйти").on_press(Message::Logout),
        ]
        .padding(10);

        let sidebar = sidebar(NonZeroU32::new(user.role.id as u32).unwrap());

        let content = column![
            text("Главная страница преподавателя").size(24),
            text("Здесь будет отображаться общая информация, расписание и т.д."),
        ]
        .spacing(20);

        container(row![
            sidebar,
            column![header_row, content]
                .spacing(15)
                .padding(Padding::from([0, 10])),
        ])
        .into()
    }

    pub fn view_grades(&self, user: &User) -> Element<'_, Message> {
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

        let table: Element<Message> = if let (Some(_), Some(discipline)) =
            (&self.selected_group, &self.selected_discipline)
        {
            if self.students.is_empty() {
                container(text("Нет студентов в этой группе")).into()
            } else {
                let grade_options: &'static [&'static str] = match discipline.control_type {
                    ControlForm::Credit => &["Зачтено", "Не зачтено"],
                    ControlForm::Exam | ControlForm::Coursework => &[
                        "Отлично",
                        "Хорошо",
                        "Удовлетворительно",
                        "Неудовлетворительно",
                    ],
                    ControlForm::Unknown => unreachable!(),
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
