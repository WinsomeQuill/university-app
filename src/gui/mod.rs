pub mod admin_dashboard;
pub mod login;
pub mod profile;
pub mod sidebar;
pub mod student_dashboard;
pub mod teacher_dashboard;

use iced::{Element, Task};
use sqlx::PgPool;
use std::num::NonZeroU32;

use crate::db::{TeacherScheduleItem, User};
use crate::gui::{
    admin_dashboard::AdminDashboard, login::LoginScreen, student_dashboard::StudentDashboard,
    teacher_dashboard::TeacherDashboard,
};

use self::teacher_dashboard::{StudentGrade, TeacherStats};
use self::{
    profile::ProfilePage,
    teacher_dashboard::{DisciplineInfo, GroupInfo},
};

#[derive(Debug, Clone)]
pub enum Message {
    LoginEvent(login::LoginMessage),
    LoginSuccess(User),
    Logout,
    PrevPage,
    NextPage,
    SelectGrade(usize),
    GoBack,
    ShowProfile,
    ShowGrades,
    ShowMain(NonZeroU32),
    TeacherSelectGroup(GroupInfo),
    TeacherSelectDiscipline(DisciplineInfo),
    TeacherSaveGrade(i64, String),
    TeacherDashboardDataLoaded {
        groups: Vec<GroupInfo>,
        disciplines: Vec<DisciplineInfo>,
        schedule: Vec<TeacherScheduleItem>,
        stats: TeacherStats,
    },
    TeacherChangeDay(i32),
    TeacherStudentsLoaded(Vec<StudentGrade>),
    TeacherScheduleLoaded(Vec<TeacherScheduleItem>),
    Error(String),
}

pub enum AppView {
    Student,
    Profile,
    TeacherMain,
    TeacherGrades,
    Admin,
}

pub struct DecanatApp {
    current_user: Option<User>,
    login_screen: LoginScreen,
    student_dashboard: StudentDashboard,
    teacher_dashboard: TeacherDashboard,
    admin_dashboard: AdminDashboard,
    profile_page: ProfilePage,
    app_view: AppView,
    pool: PgPool,
}

impl DecanatApp {
    pub fn new(pool: PgPool) -> Self {
        Self {
            current_user: None,
            login_screen: LoginScreen::new(),
            student_dashboard: StudentDashboard::new(),
            teacher_dashboard: TeacherDashboard::new(pool.clone()),
            admin_dashboard: AdminDashboard::new(),
            profile_page: ProfilePage::new(),
            app_view: AppView::Student,
            pool,
        }
    }

    fn title(&self) -> String {
        "Деканат АИС".to_string()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::PrevPage => {
                if self.current_user.is_some() && matches!(self.app_view, AppView::Student) {
                    self.student_dashboard.prev_page();
                }
                Task::none()
            }
            Message::NextPage => {
                if self.current_user.is_some() && matches!(self.app_view, AppView::Student) {
                    self.student_dashboard.next_page();
                }
                Task::none()
            }
            Message::LoginEvent(login_msg) => {
                if let login::LoginMessage::AuthResult(Ok(user)) = &login_msg {
                    let user = user.clone();
                    return Task::perform(async {}, move |_| Message::LoginSuccess(user));
                }
                Task::map(
                    self.login_screen.update(login_msg, &self.pool),
                    Message::LoginEvent,
                )
            }
            Message::LoginSuccess(user) => {
                self.current_user = Some(user.clone());
                self.app_view = match user.role.id {
                    1 => AppView::Student,
                    2 => {
                        let task = self.teacher_dashboard.set_teacher_id(user.id as u64);
                        self.app_view = AppView::TeacherMain;
                        return task;
                    }
                    3 => AppView::Admin,
                    _ => panic!("Invalid RoleID login!"),
                };

                Task::none()
            }
            Message::Logout => {
                self.current_user = None;
                self.login_screen.reset();
                Task::none()
            }
            Message::SelectGrade(index) => {
                if self.current_user.is_some() && matches!(self.app_view, AppView::Student) {
                    self.student_dashboard.select_grade(index);
                }
                Task::none()
            }
            Message::GoBack => {
                self.app_view = AppView::Student;

                if self.current_user.is_some() && matches!(self.app_view, AppView::Student) {
                    self.student_dashboard.go_back();
                }
                Task::none()
            }
            Message::ShowProfile => {
                self.app_view = AppView::Profile;
                Task::none()
            }
            Message::ShowMain(role_id) => {
                self.app_view = match role_id.get() {
                    1 => AppView::Student,
                    2 => AppView::TeacherMain,
                    3 => AppView::Admin,
                    _ => panic!("Invalid RoleID login!"),
                };
                Task::none()
            }
            Message::TeacherSaveGrade(student_id, grade) => {
                self.teacher_dashboard.save_grade(student_id, grade)
            }
            Message::TeacherDashboardDataLoaded {
                groups,
                disciplines,
                schedule,
                stats,
            } => {
                self.teacher_dashboard.set_groups(groups);
                self.teacher_dashboard.set_disciplines(disciplines);
                self.teacher_dashboard.update_schedule(schedule);
                self.teacher_dashboard.update_stats(stats);
                Task::none()
            }
            Message::TeacherScheduleLoaded(schedule) => {
                self.teacher_dashboard.update_schedule(schedule);
                Task::none()
            }
            Message::TeacherChangeDay(day) => self.teacher_dashboard.load_schedule_for_day(day),
            Message::TeacherStudentsLoaded(grades) => {
                self.teacher_dashboard.set_students(grades);
                Task::none()
            }
            Message::TeacherSelectGroup(group) => self.teacher_dashboard.select_group(group),
            Message::TeacherSelectDiscipline(discipline) => {
                self.teacher_dashboard.select_discipline(discipline)
            }
            Message::ShowGrades => {
                if let Some(user) = &self.current_user {
                    match user.role.id {
                        1 => self.app_view = AppView::Student,
                        2 => self.app_view = AppView::TeacherGrades,
                        3 => self.app_view = AppView::Admin,
                        _ => panic!("Invalid RoleID login!"),
                    }
                }
                Task::none()
            }
            Message::Error(err) => {
                eprint!("{err}");
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        if let Some(user) = &self.current_user {
            match self.app_view {
                AppView::Profile => self.profile_page.view(user),
                AppView::Student => self.student_dashboard.view(user),
                AppView::TeacherMain => self.teacher_dashboard.view_main(user),
                AppView::TeacherGrades => self.teacher_dashboard.view_grades(user),
                AppView::Admin => self.admin_dashboard.view(user),
            }
        } else {
            self.login_screen.view().map(Message::LoginEvent)
        }
    }
}
