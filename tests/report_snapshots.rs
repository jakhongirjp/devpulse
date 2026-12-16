use devpulse::{
    analysis::{
        Analysis, AuthorStats, BusFactor, HealthReport, Hotspot, Summary, Violation, WeekActivity,
    },
    model::Author,
    report::{Format, Report, render},
};

#[test]
fn report_renderers_match_snapshots() {
    let owner = Author {
        name: "Example Maintainer".into(),
        email: "maintainer@example.invalid".into(),
    };
    let guest = Author {
        name: "Guest".into(),
        email: "guest@example.invalid".into(),
    };
    let analysis = Analysis {
        summary: Summary {
            commits: 3,
            authors: 2,
            files_touched: 2,
            lines_added: 30,
            lines_deleted: 5,
            first_commit: chrono::DateTime::from_timestamp(1_767_225_600, 0),
            last_commit: chrono::DateTime::from_timestamp(1_767_398_400, 0),
            active_days: 2,
        },
        authors: vec![
            AuthorStats {
                author: owner.clone(),
                commits: 2,
                lines_added: 29,
                lines_deleted: 5,
                commit_share: 2.0 / 3.0,
            },
            AuthorStats {
                author: guest.clone(),
                commits: 1,
                lines_added: 1,
                lines_deleted: 0,
                commit_share: 1.0 / 3.0,
            },
        ],
        hotspots: vec![
            Hotspot {
                path: "src/render/report.rs".into(),
                commits: 2,
                churn: 34,
                authors: 1,
                score: 7.0,
                primary_owner: owner.clone(),
                ownership: 1.0,
            },
            Hotspot {
                path: "a.rs".into(),
                commits: 1,
                churn: 1,
                authors: 1,
                score: 0.7,
                primary_owner: guest,
                ownership: 1.0,
            },
        ],
        bus_factor: BusFactor {
            value: 1,
            key_people: vec![owner],
        },
        weekly_activity: vec![WeekActivity {
            week: "2026-W01".into(),
            commits: 3,
        }],
    };
    let health = HealthReport {
        score: 42,
        violations: vec![Violation {
            rule: "min_score",
            message: "health score 42 is below 60".into(),
        }],
    };
    let report = Report {
        repository: "example/project",
        health: &health,
        analysis: &analysis,
    };

    insta::assert_snapshot!("report_table", render(&report, Format::Table));
    insta::assert_snapshot!("report_markdown", render(&report, Format::Markdown));
    insta::assert_snapshot!("report_json", render(&report, Format::Json));
}
