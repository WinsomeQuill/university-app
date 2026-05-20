use chrono::{NaiveDate, NaiveTime};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct User {
    #[sqlx(rename = "user_id")]
    pub id: i64,
    pub login: String,
    // FIX: Нельзя хранить пароль
    pub password_hash: String,
    #[sqlx(flatten)]
    pub role: Role,
    pub last_login: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Role {
    #[sqlx(rename = "role_id")]
    pub id: i32,
    #[sqlx(rename = "role_name")]
    pub name: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct Student {
    pub student_id: i64,
    pub last_name: String,
    pub first_name: String,
    pub middle_name: Option<String>,
    pub record_book_number: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub admission_date: NaiveDate,
    pub group_id: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct Group {
    pub group_id: i32,
    pub group_number: String,
    pub formation_year: i32,
    pub specialtyid: i32,
    pub facultyid: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct Teacher {
    pub teacher_id: i64,
    pub last_name: String,
    pub first_name: String,
    pub middle_name: Option<String>,
    pub academic_degree: Option<String>,
    pub department: String,
    pub phone: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Discipline {
    pub discipline_id: i64,
    pub name: String,
    pub hours: i32,
    pub controlformid: i32,
    pub semester: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct Curriculum {
    pub curriculum_id: i32,
    pub group_id: i32,
    pub discipline_id: i64,
    pub teacher_id: i64,
    pub semester: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct Grade {
    pub grade_id: i32,
    pub student_id: i64,
    pub curriculum_id: i32,
    pub score: Option<i32>,
    pub grade_letter: Option<String>,
    pub date_received: NaiveDate,
    pub control_type: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct Schedule {
    pub schedule_id: i32,
    pub curriculum_id: i32,
    pub week_day: i32,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub classroom: String,
    pub lesson_type: String,
}

#[derive(Debug, FromRow, Clone)]
pub struct StudentWithGrade {
    #[sqlx(flatten)]
    pub student: Student,
    pub grade_name: Option<String>,
    pub score: Option<i32>,
}

#[derive(Debug, FromRow, Clone)]
pub struct DisciplineWithControlForm {
    #[sqlx(flatten)]
    pub discipline: Discipline,
    pub control_form_name: String,
    pub group_id: i32,
    pub group_name: String,
}

#[derive(Debug, FromRow, Clone)]
pub struct GroupWithSpecialtyFaculty {
    #[sqlx(flatten)]
    pub group: Group,
    pub specialty_name: String,
    pub faculty_name: String,
}

#[derive(Debug, FromRow, Clone)]
pub struct TeacherScheduleItem {
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub group_number: String,
    pub discipline_name: String,
    pub classroom: String,
    pub lesson_type_name: String,
}
