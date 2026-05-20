-- Создание базы данных
-- CREATE DATABASE university_db;
-- \c university_db;

-- ======================================================
-- 1. Справочные таблицы (базовые)
-- ======================================================

-- Роли пользователей
CREATE TABLE IF NOT EXISTS Roles (
    ID SERIAL PRIMARY KEY,
    Name VARCHAR(20) NOT NULL UNIQUE
);

-- Формы контроля
CREATE TABLE IF NOT EXISTS ControlForms (
    ID SERIAL PRIMARY KEY,
    Name VARCHAR(20) NOT NULL UNIQUE
);

-- Типы занятий
CREATE TABLE IF NOT EXISTS LessonTypes (
    ID SERIAL PRIMARY KEY,
    Name VARCHAR(30) NOT NULL UNIQUE
);

-- Типы оценок (буквенные/словесные)
CREATE TABLE IF NOT EXISTS GradeTypes (
    ID SERIAL PRIMARY KEY,
    Name VARCHAR(30) NOT NULL UNIQUE
);

-- Специальности (перенесено перед Groups)
CREATE TABLE IF NOT EXISTS Specialties (
    ID SERIAL PRIMARY KEY,
    Name VARCHAR(150) NOT NULL UNIQUE
);

-- Факультеты
CREATE TABLE IF NOT EXISTS Faculties (
    ID SERIAL PRIMARY KEY,
    Name VARCHAR(150) NOT NULL UNIQUE
);

-- ======================================================
-- 2. Основные таблицы
-- ======================================================

-- Таблица групп (теперь ссылается на Specialties и Faculties)
CREATE TABLE IF NOT EXISTS Groups (
    ID SERIAL PRIMARY KEY,
    GroupNumber VARCHAR(20) NOT NULL UNIQUE,
    FormationYear INT NOT NULL CHECK (FormationYear BETWEEN 1990 AND 2030),
    SpecialtyID INT NOT NULL REFERENCES Specialties(ID),
    FacultyID INT NOT NULL REFERENCES Faculties(ID)
);

-- Таблица пользователей (аутентификация)
CREATE TABLE IF NOT EXISTS Users (
    ID BIGSERIAL PRIMARY KEY,
    Login VARCHAR(50) UNIQUE NOT NULL,
    PasswordHash VARCHAR(255) NOT NULL,
    RoleID INT NOT NULL REFERENCES Roles(ID),
    LastLogin TIMESTAMPTZ
);

-- Таблица студентов
CREATE TABLE IF NOT EXISTS Students (
    ID BIGINT PRIMARY KEY REFERENCES Users(ID) ON DELETE CASCADE,
    LastName VARCHAR(50) NOT NULL,
    FirstName VARCHAR(50) NOT NULL,
    MiddleName VARCHAR(50),
    RecordBookNumber VARCHAR(20) UNIQUE NOT NULL,
    Phone VARCHAR(20),
    Email VARCHAR(100),
    AdmissionDate DATE NOT NULL,
    GroupID INT NOT NULL REFERENCES Groups(ID)
);

-- Таблица преподавателей
CREATE TABLE IF NOT EXISTS Teachers (
    ID BIGINT PRIMARY KEY REFERENCES Users(ID) ON DELETE CASCADE,
    LastName VARCHAR(50) NOT NULL,
    FirstName VARCHAR(50) NOT NULL,
    MiddleName VARCHAR(50),
    AcademicDegree VARCHAR(100),
    Department VARCHAR(100) NOT NULL,
    Phone VARCHAR(20),
    Email VARCHAR(100)
);

-- Таблица дисциплин
CREATE TABLE IF NOT EXISTS Disciplines (
    ID BIGSERIAL PRIMARY KEY,
    Name VARCHAR(150) NOT NULL UNIQUE,
    Hours INT NOT NULL CHECK (Hours > 0),
    ControlFormID INT NOT NULL REFERENCES ControlForms(ID),
    Semester INT NOT NULL CHECK (Semester BETWEEN 1 AND 12)
);

-- Учебный план (связь группа–дисциплина–преподаватель)
CREATE TABLE IF NOT EXISTS Curriculum (
    ID SERIAL PRIMARY KEY,
    GroupID INT NOT NULL REFERENCES Groups(ID),
    DisciplineID INT NOT NULL REFERENCES Disciplines(ID),
    TeacherID INT NOT NULL REFERENCES Teachers(ID),
    Semester INT NOT NULL CHECK (Semester BETWEEN 1 AND 12)
);

-- Оценки
CREATE TABLE IF NOT EXISTS Grades (
    ID SERIAL PRIMARY KEY,
    StudentID INT NOT NULL REFERENCES Students(ID),
    CurriculumID INT NOT NULL REFERENCES Curriculum(ID),
    Score INT CHECK (Score BETWEEN 0 AND 100),
    GradeTypeID INT NOT NULL REFERENCES GradeTypes(ID),
    DateReceived DATE NOT NULL DEFAULT CURRENT_DATE
);

-- Расписание
CREATE TABLE IF NOT EXISTS Schedule (
    ID SERIAL PRIMARY KEY,
    CurriculumID INT NOT NULL REFERENCES Curriculum(ID),
    WeekDay INT NOT NULL CHECK (WeekDay BETWEEN 1 AND 7), -- 1=пн, 7=вс
    StartTime TIME NOT NULL,
    EndTime TIME NOT NULL,
    Classroom VARCHAR(20) NOT NULL,
    LessonTypeID INT NOT NULL REFERENCES LessonTypes(ID),
    CONSTRAINT valid_time CHECK (StartTime < EndTime)
);

-- ======================================================
-- 3. Наполнение справочников
-- ======================================================

INSERT INTO Roles (Name) VALUES
    ('Студент'),
    ('Преподаватель'),
    ('Администратор')
ON CONFLICT (Name) DO NOTHING;

INSERT INTO ControlForms (Name) VALUES
    ('Экзамен'),
    ('Зачёт'),
    ('Курсовая')
ON CONFLICT (Name) DO NOTHING;

INSERT INTO LessonTypes (Name) VALUES
    ('Лекция'),
    ('Практика'),
    ('Лабораторная'),
    ('Семинар')
ON CONFLICT (Name) DO NOTHING;

INSERT INTO GradeTypes (Name) VALUES
    ('Отлично'),
    ('Хорошо'),
    ('Удовлетворительно'),
    ('Неудовлетворительно'),
    ('Зачтено'),
    ('Не зачтено')
ON CONFLICT (Name) DO NOTHING;

INSERT INTO Specialties (Name) VALUES
    ('Информационные системы и технологии'),
    ('Программная инженерия'),
    ('Прикладная математика и информатика'),
    ('Бизнес-информатика')
ON CONFLICT (Name) DO NOTHING;

INSERT INTO Faculties (Name) VALUES
    ('Факультет информационных технологий'),
    ('Факультет прикладной математики'),
    ('Экономический факультет')
ON CONFLICT (Name) DO NOTHING;

-- ======================================================
-- 4. Создание пользователя-администратора
-- ======================================================

INSERT INTO Users (Login, PasswordHash, RoleID)
SELECT 'admin', '$2a$12$n37RtCnQPNnIYgVmBdbWBeNDj/533TNfHLLu.4V9G/qNgQUTJkPuS', ID
FROM Roles
WHERE Name = 'Администратор'
ON CONFLICT (Login) DO NOTHING;

-- ======================================================
-- 5. Индексы для производительности
-- ======================================================

-- Индексы на внешние ключи
CREATE INDEX IF NOT EXISTS idx_groups_specialty ON Groups(SpecialtyID);
CREATE INDEX IF NOT EXISTS idx_groups_faculty ON Groups(FacultyID);
CREATE INDEX IF NOT EXISTS idx_students_group ON Students(GroupID);
CREATE INDEX IF NOT EXISTS idx_curriculum_group ON Curriculum(GroupID);
CREATE INDEX IF NOT EXISTS idx_curriculum_teacher ON Curriculum(TeacherID);
CREATE INDEX IF NOT EXISTS idx_grades_student ON Grades(StudentID);
CREATE INDEX IF NOT EXISTS idx_schedule_day ON Schedule(WeekDay);
CREATE INDEX IF NOT EXISTS idx_users_role ON Users(RoleID);
CREATE INDEX IF NOT EXISTS idx_disciplines_controlform ON Disciplines(ControlFormID);
CREATE INDEX IF NOT EXISTS idx_schedule_lessontype ON Schedule(LessonTypeID);
CREATE INDEX IF NOT EXISTS idx_specialties_name ON Specialties(Name);
CREATE INDEX IF NOT EXISTS idx_faculties_name ON Faculties(Name);

