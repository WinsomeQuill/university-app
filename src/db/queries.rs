use crate::db::models::*;
use sqlx::Error;
use sqlx::FromRow;
use sqlx::PgPool;

#[derive(Debug, FromRow)]
pub struct GradeWithDetails {
    #[sqlx(flatten)]
    pub grade: Grade,
    #[sqlx(flatten)]
    pub curriculum: Curriculum,
    #[sqlx(flatten)]
    pub discipline: Discipline,
}

pub async fn authenticate(
    pool: &PgPool,
    login: &str,
    password: &str,
) -> Result<Option<User>, Error> {
    let user = sqlx::query_as::<_, User>(
        "
        SELECT
            u.id as user_id,
            login,
            passwordhash as password_hash,
            lastlogin as last_login,
            r.Name as role_name,
            r.id as role_id
        FROM
            users as u,
            roles as r
        WHERE
            login = $1 AND u.roleid = r.ID
        ",
    )
    .bind(login)
    .fetch_optional(pool)
    .await?;
    if let Some(user) = user
        && bcrypt::verify(password, &user.password_hash).unwrap_or(false)
    {
        // обновим last_login
        sqlx::query("UPDATE users SET lastlogin = NOW() WHERE id = $1")
            .bind(user.id)
            .execute(pool)
            .await?;
        return Ok(Some(user));
    }
    Ok(None)
}

pub async fn get_student_by_user_id(pool: &PgPool, user_id: i32) -> Result<Option<Student>, Error> {
    sqlx::query_as::<_, Student>("SELECT * FROM students WHERE student_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn get_grades_for_student(
    pool: &PgPool,
    student_id: i32,
) -> Result<Vec<GradeWithDetails>, Error> {
    let rows = sqlx::query_as::<_, GradeWithDetails>(
        r#"
        SELECT 
            g.grade_id as "grade_id",
            g.student_id as "student_id",
            g.score as "score",
            g.grade_letter as "grade_letter",
            g.date_received as "date_received",
            g.control_type as "control_type",
            c.curriculum_id as "curriculum_id",
            c.group_id as "group_id",
            c.discipline_id as "curriculum_discipline_id",
            c.teacher_id as "teacher_id",
            c.semester as "semester",
            d.discipline_id as "discipline_id",
            d.name as "discipline_name",
            d.hours as "hours",
            d.control_form as "discipline_control_form",
            d.semester as "discipline_semester"
        FROM grades g
        JOIN curriculum c ON g.curriculum_id = c.curriculum_id
        JOIN disciplines d ON c.discipline_id = d.discipline_id
        WHERE g.student_id = $1
        "#,
    )
    .bind(student_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

// Аналогично остальные CRUD операции...
