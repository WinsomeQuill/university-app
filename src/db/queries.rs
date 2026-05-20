use sqlx::Error;
use sqlx::FromRow;
use sqlx::PgPool;

use crate::db::models::*;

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

pub async fn get_students_by_discipline_and_group(
    pool: &PgPool,
    discipline_id: i64,
    group_id: i32,
) -> Result<Vec<StudentWithGrade>, Error> {
    let rows = sqlx::query_as::<_, StudentWithGrade>(
        r#"
        SELECT
            s.id AS student_id,
            s.lastname AS last_name,
            s.firstname AS first_name,
            s.middlename AS middle_name,
            s.recordbooknumber AS record_book_number,
            s.phone,
            s.email,
            s.admissiondate AS admission_date,
            s.groupid as group_id,
            gt.name AS grade_name,
            gr.score
        FROM students s
        JOIN groups g ON s.groupId = g.id
        JOIN curriculum c ON c.groupId = g.id
        LEFT JOIN grades gr ON gr.studentId = s.id AND gr.curriculumId = c.id
        LEFT JOIN gradeTypes gt ON gr.gradeTypeId = gt.id
        WHERE c.disciplineId = $1
          AND g.id = $2
        ORDER BY s.lastName, s.firstName
        "#,
    )
    .bind(discipline_id)
    .bind(group_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_disciplines_by_teacher(
    pool: &PgPool,
    teacher_id: u64,
) -> Result<Vec<DisciplineWithControlForm>, Error> {
    let rows = sqlx::query_as::<_, DisciplineWithControlForm>(
        r#"
        SELECT
            d.id AS discipline_id,
            d.name,
            d.hours,
            d.semester,
            cf.name AS control_form_name,
            d.controlFormId,
            g.id AS group_id,
            g.groupnumber AS group_name
        FROM disciplines d
        JOIN curriculum c ON c.disciplineId = d.id
        JOIN teachers t ON c.teacherId = t.id
        JOIN controlForms cf ON d.controlFormId = cf.id
        JOIN groups g ON c.groupId = g.id
        WHERE t.id = $1
        GROUP BY d.id, d.name, d.hours, d.semester, cf.name, d.controlFormId, g.id, g.groupNumber
        ORDER BY g.groupNumber, d.name
        "#,
    )
    .bind(teacher_id as i64)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_groups_by_teacher(
    pool: &PgPool,
    teacher_id: u64,
) -> Result<Vec<GroupWithSpecialtyFaculty>, Error> {
    let rows = sqlx::query_as::<_, GroupWithSpecialtyFaculty>(
        r#"
        SELECT
            g.id AS group_id,
            g.groupnumber AS group_number,
            g.formationyear AS formation_year,
            sp.name AS specialty_name,
            f.name AS faculty_name,
            g.specialtyid,
            g.facultyid
        FROM groups g
        JOIN curriculum c ON c.groupId = g.id
        JOIN teachers t ON c.teacherId = t.id
        JOIN specialties sp ON g.specialtyId = sp.id
        JOIN faculties f ON g.facultyId = f.id
        WHERE t.id = $1
        GROUP BY g.id, g.groupnumber, g.formationyear, sp.name, f.name, g.specialtyid, g.facultyid
        ORDER BY g.groupnumber
        "#,
    )
    .bind(teacher_id as i64)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn save_grade_to_db(
    pool: &PgPool,
    student_id: i64,
    discipline_id: i64,
    group_id: i32,
    teacher_id: i64,
    grade_value: &str,
) -> Result<(), Error> {
    let curriculum_id = sqlx::query_scalar!(
        r#"
        SELECT id
        FROM curriculum
        WHERE disciplineid = $1::BIGINT AND groupid = $2 AND teacherid = $3::BIGINT
        "#,
        discipline_id,
        group_id,
        teacher_id
    )
    .fetch_one(pool)
    .await?;

    let (grade_type_id, score) = match grade_value {
        "Отлично" => (1, Some(100)),
        "Хорошо" => (2, Some(75)),
        "Удовлетворительно" => (3, Some(55)),
        "Неудовлетворительно" => (4, Some(30)),
        "Зачтено" => (5, None),
        "Не зачтено" => (6, None),
        _ => return Err(Error::Protocol("Unknown grade".into())),
    };

    let grade_id = sqlx::query_scalar!(
        r#"
        SELECT id
        FROM grades
        WHERE studentid = $1::BIGINT AND curriculumid = $2
        "#,
        student_id,
        curriculum_id
    )
    .fetch_optional(pool)
    .await?;

    if let Some(grade_id) = grade_id {
        sqlx::query!(
            r#"
            UPDATE grades
            SET gradetypeid = $1, score = $2, datereceived = CURRENT_DATE
            WHERE id = $3
            "#,
            grade_type_id,
            score,
            grade_id
        )
        .execute(pool)
        .await?;
    } else {
        sqlx::query!(
            r#"
            INSERT INTO grades (studentid, curriculumid, gradetypeid, score, datereceived)
            VALUES ($1::BIGINT, $2, $3, $4, CURRENT_DATE)
            "#,
            student_id,
            curriculum_id,
            grade_type_id,
            score
        )
        .execute(pool)
        .await?;
    }

    Ok(())
}

pub async fn get_teacher_schedule(
    pool: &PgPool,
    teacher_id: i64,
    weekday: i32,
) -> Result<Vec<TeacherScheduleItem>, Error> {
    let rows = sqlx::query_as::<_, TeacherScheduleItem>(
        r#"
        SELECT
            s.starttime AS start_time,
            s.endtime AS end_time,
            g.groupnumber AS group_number,
            d.name AS discipline_name,
            s.classroom,
            lt.name AS lesson_type_name
        FROM schedule s
        JOIN curriculum c ON s.curriculumid = c.id
        JOIN groups g ON c.groupid = g.id
        JOIN disciplines d ON c.disciplineid = d.id
        JOIN lessonTypes lt ON s.lessontypeid = lt.id
        WHERE c.teacherid = $1 AND s.weekday = $2
        ORDER BY s.starttime
        "#,
    )
    .bind(teacher_id)
    .bind(weekday)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
