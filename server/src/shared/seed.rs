use sqlx::PgPool;

struct DemoEmployee {
    name: &'static str,
    position: &'static str,
    department: &'static str,
    entries: &'static [DemoEntry],
}

struct DemoEntry {
    task: &'static str,
    start_offset_minutes: i32,
    duration_minutes: i32,
}

const DEMO_EMPLOYEES: &[DemoEmployee] = &[
    DemoEmployee {
        name: "Алексей Смирнов",
        position: "Senior Frontend Developer",
        department: "Отдел разработки",
        entries: &[
            DemoEntry { task: "Разработка компонентов дизайн-системы и карточек", start_offset_minutes: 300, duration_minutes: 125 },
            DemoEntry { task: "Оптимизация производительности рендеринга таблиц", start_offset_minutes: 140, duration_minutes: 80 },
        ],
    },
    DemoEmployee {
        name: "Екатерина Васильева",
        position: "UI/UX Designer",
        department: "Отдел дизайна",
        entries: &[
            DemoEntry { task: "Проектирование интерактивного интерфейса таймера и отчетов", start_offset_minutes: 280, duration_minutes: 160 },
        ],
    },
    DemoEmployee {
        name: "Дмитрий Кузнецов",
        position: "Backend Tech Lead",
        department: "Отдел разработки",
        entries: &[
            DemoEntry { task: "Проектирование схемы Postgres и сервисной архитектуры", start_offset_minutes: 240, duration_minutes: 195 },
        ],
    },
];

pub async fn seed_if_empty(pool: &PgPool) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query!("LOCK TABLE employees IN EXCLUSIVE MODE").execute(&mut *tx).await?;

    let has_employees = sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM employees) AS "exists!""#)
        .fetch_one(&mut *tx)
        .await?;
    if has_employees {
        return tx.commit().await;
    }

    for employee in DEMO_EMPLOYEES {
        let employee_id = sqlx::query_scalar!(
            "INSERT INTO employees (name, position, department) VALUES ($1, $2, $3) RETURNING id",
            employee.name,
            employee.position,
            employee.department,
        )
        .fetch_one(&mut *tx)
        .await?;

        for entry in employee.entries {
            sqlx::query!(
                r#"
                INSERT INTO time_entries (employee_id, task_description, start_time, end_time, status)
                VALUES ($1, $2, now() - make_interval(mins => $3), now() - make_interval(mins => $3 - $4), 'completed')
                "#,
                employee_id,
                entry.task,
                entry.start_offset_minutes,
                entry.duration_minutes,
            )
            .execute(&mut *tx)
            .await?;
        }
    }

    tracing::info!("база наполнена демо-данными");
    tx.commit().await
}
