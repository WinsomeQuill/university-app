pub mod admin_dashboard;
pub mod login;
pub mod profile;
pub mod sidebar;
pub mod student_dashboard;
pub mod teacher_dashboard;

use iced::{Element, Task};
use sqlx::PgPool;
use std::num::NonZeroU32;

use crate::db::User;
use crate::gui::admin_dashboard::AdminDashboard;
use crate::gui::login::LoginScreen;
use crate::gui::student_dashboard::StudentDashboard;
use crate::gui::teacher_dashboard::TeacherDashboard;

use self::profile::ProfilePage;
use self::teacher_dashboard::{DisciplineInfo, GroupInfo};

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
    ShowMain(NonZeroU32),
    TeacherSelectGroup(GroupInfo),
    TeacherSelectDiscipline(DisciplineInfo),
    TeacherSaveGrade(i32, String),
}

pub enum AppView {
    Student,
    Profile,
    Teacher,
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
            teacher_dashboard: TeacherDashboard::new(),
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
                self.app_view = match user.role.id {
                    1 => AppView::Student,
                    2 => AppView::Teacher,
                    3 => AppView::Admin,
                    _ => panic!("Invalid RoleID login!"),
                };

                self.current_user = Some(user);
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
                    2 => AppView::Teacher,
                    3 => AppView::Admin,
                    _ => panic!("Invalid RoleID login!"),
                };
                Task::none()
            }
            Message::TeacherSelectGroup(group) => {
                self.teacher_dashboard.select_group(group);
                Task::none()
            }
            Message::TeacherSelectDiscipline(discipline) => {
                self.teacher_dashboard.select_discipline(discipline);
                Task::none()
            }
            Message::TeacherSaveGrade(student_id, grade) => {
                self.teacher_dashboard.save_grade(student_id, grade);
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        if let Some(user) = &self.current_user {
            match self.app_view {
                AppView::Profile => self.profile_page.view(user),
                AppView::Student => self.student_dashboard.view(user),
                AppView::Teacher => self.teacher_dashboard.view(user),
                AppView::Admin => self.admin_dashboard.view(user),
            }
        } else {
            self.login_screen.view().map(Message::LoginEvent)
        }
    }
}
