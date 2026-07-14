use crate::app::{App, SettingsField, ViewMode};
use crate::config::Theme;
use chrono::{TimeZone, Timelike, Utc};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap, Sparkline},
};
use std::sync::atomic::Ordering;

struct ThemeColors {
    cyan: Color,
    green: Color,
    gray: Color,
    bg_selected: Color,
    text: Color,
    bg: Color,
}

impl ThemeColors {
    fn from_theme(theme: Theme) -> Self {
        match theme {
            Theme::Black => ThemeColors {
                cyan: Color::Cyan,
                green: Color::Green,
                gray: Color::DarkGray,
                bg_selected: Color::Rgb(40, 44, 52),
                text: Color::White,
                bg: Color::Black,
            },
            Theme::White => ThemeColors {
                cyan: Color::Blue,
                green: Color::DarkGray,
                gray: Color::Rgb(100, 100, 100),
                bg_selected: Color::Rgb(220, 220, 220),
                text: Color::Black,
                bg: Color::White,
            },
            Theme::DeepBlue => ThemeColors {
                cyan: Color::Rgb(0, 191, 255),
                green: Color::Rgb(144, 238, 144),
                gray: Color::Rgb(112, 128, 144),
                bg_selected: Color::Rgb(25, 25, 112),
                text: Color::Rgb(240, 248, 255),
                bg: Color::Rgb(0, 0, 128),
            },
            Theme::Matrix => ThemeColors {
                cyan: Color::Rgb(0, 255, 0),
                green: Color::Rgb(0, 128, 0),
                gray: Color::Rgb(0, 100, 0),
                bg_selected: Color::Rgb(0, 50, 0),
                text: Color::Rgb(0, 255, 0),
                bg: Color::Black,
            },
        }
    }
}

fn draw_boss_screen(f: &mut Frame, area: Rect) {
    let block = Block::default().style(Style::default().bg(Color::Black).fg(Color::Gray));
    f.render_widget(block, area);

    let lines = vec![
        Line::from(Span::styled(
            "toor@linux-desktop:~/workspace/ultra-fast-news$ cargo build --release",
            Style::default().fg(Color::Green),
        )),
        Line::from(Span::raw(
            "   Compiling news-tui-app v0.1.0 (/workspace/ultra-fast-news)",
        )),
        Line::from(Span::raw(
            "    Building [=========================================>] 145/145: app.rs, ui.rs",
        )),
        Line::from(Span::raw("   Compiling ratatui v0.26.1")),
        Line::from(Span::raw("   Compiling tokio v1.37.0")),
        Line::from(Span::raw("   Compiling crossterm v0.27.0")),
        Line::from(Span::styled(
            "    Finished release [optimized] target(s) in 1m 12s",
            Style::default().fg(Color::Green),
        )),
        Line::from(Span::raw(
            "toor@linux-desktop:~/workspace/ultra-fast-news$ ./target/release/news-tui-app",
        )),
        Line::from(Span::raw("[INFO] Starting background engine task...")),
        Line::from(Span::raw(
            "[INFO] Database pool initialized with 8 connections.",
        )),
        Line::from(Span::raw(
            "[DEBUG] Initializing TLS socket client for fetchers...",
        )),
        Line::from(Span::raw("[DEBUG] Connected to Google Alert feed broker.")),
        Line::from(Span::raw(
            "[DEBUG] Loading category metadata mapping... Done.",
        )),
        Line::from(Span::raw(
            "[INFO] Engine fully operational. Waiting for tasks...",
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Executing cargo check...",
            Style::default().fg(Color::Yellow),
        )),
        Line::from(Span::raw(
            "    Checking news-tui-app v0.1.0 (/workspace/ultra-fast-news)",
        )),
        Line::from(Span::styled(
            "    Finished dev [unoptimized + debuginfo] target(s) in 0.84s",
            Style::default().fg(Color::Green),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "systemd[1]: Started Ultra-Fast-Millisecond-News TUI daemon.",
            Style::default().fg(Color::Green),
        )),
        Line::from(Span::raw("systemd[1]: news-tui.service: Succeeded.")),
        Line::from(Span::raw(
            "systemd[1]: news-tui.service: Consumed 2.145s CPU time.",
        )),
    ];
    let p = Paragraph::new(lines);
    f.render_widget(p, area);
}

pub fn draw(f: &mut Frame, app: &mut App) {
    if app.boss_mode {
        draw_boss_screen(f, f.area());
        return;
    }

    let colors = ThemeColors::from_theme(app.config.theme);

    f.render_widget(
        Block::default().style(Style::default().bg(colors.bg)),
        f.area(),
    );

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(f.area());

    match app.view_mode {
        ViewMode::Reading => draw_reading_view(f, app, chunks[0], &colors),
        ViewMode::Main => draw_main_view(f, app, chunks[0], &colors),
        ViewMode::Settings => draw_settings_view(f, app, chunks[0], &colors),
        ViewMode::Insights => draw_insights_view(f, app, chunks[0], &colors),
        ViewMode::Markets => draw_markets_view(f, app, chunks[0], &colors),
        ViewMode::Brief => draw_brief_view(f, app, chunks[0], &colors),
    }

    draw_help_bar(f, app, chunks[1], &colors);

    if app.is_searching {
        draw_search_popup(f, app, &colors);
    }

    if app.is_showing_help {
        draw_help_popup(f, app, &colors);
    }
}

fn draw_main_view(f: &mut Frame, app: &mut App, area: Rect, colors: &ThemeColors) {
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    draw_header(f, app, main_layout[0], colors);

    let content_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(24), Constraint::Min(0)])
        .split(main_layout[1]);

    {
        let highlight_counts = &app.highlight_unread_counts;

        let categories: Vec<ListItem> = app
            .categories
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let display_name = if *c == "All" {
                    let sum: usize = highlight_counts.values().sum();
                    if sum > 0 {
                        format!(" All [{}|{}*]", app.total_sources, sum)
                    } else {
                        format!(" All [{}]", app.total_sources)
                    }
                } else {
                    let count = app.category_counts.get(*c).cloned().unwrap_or(0);
                    let hc = highlight_counts.get(*c).cloned().unwrap_or(0);
                    if hc > 0 {
                        format!(" {} [{}|{}*]", c, count, hc)
                    } else {
                        format!(" {} [{}]", c, count)
                    }
                };

                let mut style = Style::default().fg(colors.text);
                if i == app.selected_category {
                    style = style.fg(colors.cyan).add_modifier(Modifier::BOLD);
                }
                ListItem::new(display_name).style(style)
            })
            .collect();

        let categories_block = Block::default()
            .title(" Categories ")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(colors.gray));

        f.render_widget(
            List::new(categories).block(categories_block),
            content_chunks[0],
        );
    }

    // Pre-calculate lowercased keywords outside the loop to avoid allocations per item
    let highlight_keywords_lower: Vec<String> = app
        .config
        .highlight_keywords
        .iter()
        .filter(|k| !k.is_empty())
        .map(|k| k.to_lowercase())
        .collect();

    // News Feed
    let items: Vec<ListItem> = app
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let mut style = Style::default();
            if i == app.selected_item {
                style = style.bg(colors.bg_selected).add_modifier(Modifier::BOLD);
            }

            let mut title_style = Style::default().fg(colors.text);
            let mut is_highlighted = false;

            if !highlight_keywords_lower.is_empty() {
                let title_lower = item.title.to_lowercase();
                for keyword in &highlight_keywords_lower {
                    if title_lower.contains(keyword) {
                        is_highlighted = true;
                        break;
                    }
                }
            }

            if is_highlighted {
                title_style = title_style
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
                    .add_modifier(Modifier::ITALIC);
                if i != app.selected_item {
                    style = style.bg(Color::Rgb(40, 40, 0));
                }
            }

            let source_style = if item.read {
                Style::default().fg(colors.gray).add_modifier(Modifier::DIM)
            } else {
                Style::default().fg(colors.green)
            };

            if item.read && !is_highlighted {
                title_style = title_style.fg(colors.gray).add_modifier(Modifier::DIM);
            }

            let threat_level = crate::app::classify_threat(&item.title);
            let threat_span = match threat_level {
                crate::app::ThreatLevel::Critical => Some(Span::styled(" [CRIT]", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))),
                crate::app::ThreatLevel::High => Some(Span::styled(" [HIGH]", Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD))),
                crate::app::ThreatLevel::Medium => Some(Span::styled(" [MED]", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))),
                _ => None,
            };

            let mut line_spans = vec![
                if item.read {
                    Span::styled(
                        format!("    {} ", item.formatted_time),
                        Style::default().fg(colors.gray).add_modifier(Modifier::DIM),
                    )
                } else {
                    Span::styled(
                        format!("  • {} ", item.formatted_time),
                        Style::default()
                            .fg(colors.cyan)
                            .add_modifier(Modifier::BOLD),
                    )
                },
                Span::styled(format!(" {} ", item.formatted_source), source_style),
            ];
            if let Some(ts) = threat_span {
                line_spans.push(ts);
            }
            line_spans.push(Span::styled(&item.title, title_style));

            let content = Line::from(line_spans);

            ListItem::new(content).style(style)
        })
        .collect();

    let feed_title = if app.search_query.is_empty() {
        format!(
            " {} - Stealthy Feed ",
            app.categories[app.selected_category]
        )
    } else {
        format!(" Search: '{}' ", app.search_query)
    };

    let news_block = Block::default()
        .title(feed_title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.gray));

    let mut state = ListState::default();
    state.select(Some(app.selected_item));
    let target_chunk = content_chunks[1];
    f.render_stateful_widget(List::new(items).block(news_block), target_chunk, &mut state);
}

fn draw_header(f: &mut Frame, app: &App, area: Rect, colors: &ThemeColors) {
    let now = Utc::now();
    let hour = now.hour();
    let is_active = (app.config.active_hours_start..app.config.active_hours_end).contains(&hour);
    let mode_str = if is_active { "ACTIVE" } else { "IDLE" };
    let mode_color = if is_active {
        colors.green
    } else {
        Color::Yellow
    };

    let is_syncing_now = app.db.is_syncing.load(Ordering::Relaxed);
    let sync_text = if is_syncing_now {
        "Syncing...".to_string()
    } else {
        format!("Sync: {}s", app.refresh_countdown)
    };
    let sync_color = if is_syncing_now {
        colors.cyan
    } else {
        Color::Yellow
    };

    let mut spans = vec![
        Span::styled(
            " LIVE NEWS TUI ",
            Style::default()
                .fg(colors.bg)
                .bg(colors.cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            format!(" {} ", mode_str),
            Style::default()
                .fg(colors.bg)
                .bg(mode_color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" | "),
        Span::styled(
            format!("Items: {} | Sources: {}", app.stats.0, app.stats.1),
            Style::default().fg(colors.gray),
        ),
        Span::raw(" | "),
        Span::styled(
            sync_text,
            Style::default().fg(sync_color).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" | "),
        Span::styled(
            format!("Theme: {:?}", app.config.theme),
            Style::default().fg(colors.cyan),
        ),
    ];

    if let Some(weather) = &app.weather_data {
        spans.push(Span::raw(" | "));
        spans.push(Span::styled(
            format!(
                "{} {:.1}°C (Feels like {:.1}°C) | {} | Wind: {} {} km/h | Hum: {}%",
                weather.current.icon,
                weather.current.temp_c,
                weather.current.feels_like_c,
                weather.current.description,
                weather.current.wind_dir,
                weather.current.wind_speed_kmh,
                weather.current.humidity,
            ),
            Style::default().fg(colors.green),
        ));
    }

    let header_content = Line::from(spans);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.gray));

    f.render_widget(Paragraph::new(header_content).block(block), area);
}

fn draw_help_bar(f: &mut Frame, app: &App, area: Rect, colors: &ThemeColors) {
    let help_text = if app.view_mode == ViewMode::Reading {
        " [j/k] scroll | [o] open in browser | [Esc/q] back "
    } else if app.view_mode == ViewMode::Insights {
        " [Esc/q/i] back "
    } else if app.view_mode == ViewMode::Markets || app.view_mode == ViewMode::Brief {
        " [1] Feed | [2] Markets | [3] AI Brief | [Esc/q] back "
    } else if app.view_mode == ViewMode::Settings {
        " [j/k] navigate | [Enter] edit/run | [Esc/q/c] back | [Del] remove "
    } else if app.is_searching {
        " [Enter] search | [Esc] cancel "
    } else {
        " [1] Feed | [2] Markets | [3] AI Brief | [/] search | [i] insights | [c] settings | [t] theme | [Enter] read | [r] refresh | [h] highlights | [m] mark all read | [b] boss | [q] quit | [?] help "
    };

    let help_content = Line::from(vec![Span::styled(
        help_text,
        Style::default()
            .fg(colors.bg)
            .bg(colors.cyan)
            .add_modifier(Modifier::BOLD),
    )]);

    f.render_widget(Paragraph::new(help_content), area);
}

fn extract_summary(desc: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();
    for c in desc.chars() {
        current.push(c);
        if c == '.' || c == '!' || c == '?' {
            let trimmed = current.trim().to_string();
            if !trimmed.is_empty() && trimmed.split_whitespace().count() > 3 {
                sentences.push(trimmed);
            }
            current.clear();
        }
    }
    let trimmed = current.trim().to_string();
    if !trimmed.is_empty() && trimmed.split_whitespace().count() > 3 {
        sentences.push(trimmed);
    }

    let mut scored: Vec<(usize, String, f64)> = sentences
        .into_iter()
        .enumerate()
        .map(|(idx, s)| {
            let word_count = s.split_whitespace().count();
            let mut score = 0.0;
            if (10..=25).contains(&word_count) {
                score += 5.0;
            } else if (5..10).contains(&word_count) {
                score += 2.0;
            } else if (25..40).contains(&word_count) {
                score += 1.5;
            }
            score += (10.0 / (idx as f64 + 1.0)).min(5.0);
            (idx, s, score)
        })
        .collect();

    scored.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(3);
    scored.sort_by_key(|a| a.0);
    scored.into_iter().map(|a| a.1).collect()
}

fn highlight_line<'a>(
    text: &'a str,
    keywords: &[String],
    normal_style: Style,
    highlight_style: Style,
) -> Vec<Span<'a>> {
    if keywords.is_empty() || text.is_empty() {
        return vec![Span::styled(text, normal_style)];
    }
    let mut matches = Vec::new();
    let text_lower = text.to_lowercase();
    for keyword in keywords {
        if keyword.is_empty() {
            continue;
        }
        let kw_lower = keyword.to_lowercase();
        let mut start = 0;
        while let Some(idx) = text_lower[start..].find(&kw_lower) {
            let match_start = start + idx;
            let match_end = match_start + keyword.len();
            matches.push((match_start, match_end));
            start = match_end;
        }
    }
    if matches.is_empty() {
        return vec![Span::styled(text, normal_style)];
    }
    matches.sort_by_key(|m| m.0);
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for m in matches {
        if let Some(last) = merged.last_mut() {
            if m.0 <= last.1 {
                last.1 = last.1.max(m.1);
            } else {
                merged.push(m);
            }
        } else {
            merged.push(m);
        }
    }

    let mut spans = Vec::new();
    let mut last_idx = 0;
    for (start, end) in merged {
        if start > last_idx {
            spans.push(Span::styled(&text[last_idx..start], normal_style));
        }
        spans.push(Span::styled(&text[start..end], highlight_style));
        last_idx = end;
    }
    if last_idx < text.len() {
        spans.push(Span::styled(&text[last_idx..], normal_style));
    }
    spans
}

fn draw_reading_view(f: &mut Frame, app: &App, area: Rect, colors: &ThemeColors) {
    if app.items.is_empty() || app.selected_item >= app.items.len() {
        let empty_msg = Paragraph::new("No items selected or feed is empty.").block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(colors.gray)),
        );
        f.render_widget(empty_msg, area);
        return;
    }
    let item = &app.items[app.selected_item];

    let datetime = Utc
        .timestamp_opt(item.timestamp, 0)
        .latest()
        .unwrap_or_else(|| Utc.timestamp_opt(0, 0).unwrap());
    let offset = chrono::FixedOffset::east_opt(7 * 3600).unwrap();
    let local_datetime = datetime.with_timezone(&offset);
    let time_str = local_datetime.format("%Y-%m-%d %H:%M:%S WIB").to_string();

    let normal_style = Style::default().fg(colors.text);
    let highlight_style = Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD)
        .add_modifier(Modifier::ITALIC);

    // Keep summary sentences alive in the scope of draw_reading_view
    let summary_sentences = item
        .description
        .as_ref()
        .map(|desc| extract_summary(desc))
        .unwrap_or_default();

    let mut text = vec![
        Line::from(highlight_line(
            &item.title,
            &app.config.highlight_keywords,
            Style::default()
                .fg(colors.cyan)
                .add_modifier(Modifier::BOLD),
            highlight_style,
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("Source: ", Style::default().fg(colors.gray)),
            Span::styled(&item.source, Style::default().fg(colors.green)),
            Span::raw(" | "),
            Span::styled("Time: ", Style::default().fg(colors.gray)),
            Span::raw(time_str),
        ]),
        Line::from(vec![
            Span::styled("URL: ", Style::default().fg(colors.gray)),
            Span::styled(
                &item.url,
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::UNDERLINED),
            ),
        ]),
        Line::from(""),
    ];

    if !summary_sentences.is_empty() {
        text.push(Line::from(Span::styled(
            "--- Quick Summary (Top 3 Key Sentences) ---",
            Style::default()
                .fg(colors.cyan)
                .add_modifier(Modifier::BOLD),
        )));
        for sentence in &summary_sentences {
            let mut spans = vec![Span::styled("• ", Style::default().fg(colors.cyan))];
            spans.extend(highlight_line(
                sentence,
                &app.config.highlight_keywords,
                normal_style,
                highlight_style,
            ));
            text.push(Line::from(spans));
        }
        text.push(Line::from(""));
    }

    if let Some(desc) = &item.description {
        text.push(Line::from(Span::styled(
            "--- Full Content ---",
            Style::default().fg(colors.gray).add_modifier(Modifier::DIM),
        )));
        for line in desc.lines() {
            text.push(Line::from(highlight_line(
                line,
                &app.config.highlight_keywords,
                normal_style,
                highlight_style,
            )));
        }
    }

    let block = Block::default()
        .title(" Article Details ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.cyan));

    f.render_widget(
        Paragraph::new(text)
            .block(block)
            .wrap(Wrap { trim: true })
            .scroll((app.reading_scroll as u16, 0)),
        area,
    );
}

fn draw_search_popup(f: &mut Frame, app: &App, colors: &ThemeColors) {
    let area = centered_rect(50, 10, f.area());

    let title = " Stealthy Search ";

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.cyan))
        .style(Style::default().bg(colors.bg));

    let search_text = Paragraph::new(format!(" > {}", app.search_query))
        .block(block)
        .style(Style::default().fg(colors.text));

    f.render_widget(Clear, area);
    f.render_widget(search_text, area);
}

fn draw_help_popup(f: &mut Frame, _app: &App, colors: &ThemeColors) {
    let area = centered_rect(60, 75, f.area());

    let text = vec![
        Line::from(Span::styled(
            "Stealthy Terminal Shortcuts",
            Style::default()
                .fg(colors.cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(" [/] ", Style::default().fg(colors.green)),
            Span::raw(" Local Search (Current Category)"),
        ]),
        Line::from(vec![
            Span::styled(" [c] ", Style::default().fg(colors.green)),
            Span::raw(" Open Settings Menu (Alerts, Custom RSS, keywords, hours, etc.)"),
        ]),
        Line::from(vec![
            Span::styled(" [i] ", Style::default().fg(colors.green)),
            Span::raw(" Open Insights & Analytics Metrics Dashboard"),
        ]),
        Line::from(vec![
            Span::styled(" [t] ", Style::default().fg(colors.green)),
            Span::raw(" Toggle Theme Engine"),
        ]),
        Line::from(vec![
            Span::styled(" [o] ", Style::default().fg(colors.green)),
            Span::raw(" Open in Web Browser"),
        ]),
        Line::from(vec![
            Span::styled(" [Enter] ", Style::default().fg(colors.green)),
            Span::raw(" Read Article (TUI)"),
        ]),
        Line::from(vec![
            Span::styled(" [Esc/q] ", Style::default().fg(colors.green)),
            Span::raw(" Back / Close popup / Exit Search"),
        ]),
        Line::from(vec![
            Span::styled(" [h/l] ", Style::default().fg(colors.green)),
            Span::raw(" Switch Categories"),
        ]),
        Line::from(vec![
            Span::styled(" [j/k] ", Style::default().fg(colors.green)),
            Span::raw(" Navigate Feed / Scroll Reading View"),
        ]),
        Line::from(vec![
            Span::styled(" [r] ", Style::default().fg(colors.green)),
            Span::raw(" Force Manual Background Refresh Sync"),
        ]),
        Line::from(vec![
            Span::styled(" [h] ", Style::default().fg(colors.green)),
            Span::raw(" Toggle Filter Highlight Keywords Only"),
        ]),
        Line::from(vec![
            Span::styled(" [m] ", Style::default().fg(colors.green)),
            Span::raw(" Mark All Articles in Current Category as Read"),
        ]),
        Line::from(vec![
            Span::styled(" [b] ", Style::default().fg(colors.green)),
            Span::raw(" Boss Key: Instantly Hide Content / Show Compile Log"),
        ]),
        Line::from(vec![
            Span::styled(" [?] ", Style::default().fg(colors.green)),
            Span::raw(" Show Help"),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Powered by Rust, SQLite & Reqwest",
            Style::default().fg(colors.gray),
        )),
    ];

    let block = Block::default()
        .title(" Help ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.cyan))
        .style(Style::default().bg(colors.bg));

    let help_text = Paragraph::new(text)
        .block(block)
        .wrap(Wrap { trim: true })
        .style(Style::default().fg(colors.text));

    f.render_widget(Clear, area);
    f.render_widget(help_text, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn draw_settings_view(f: &mut Frame, app: &mut App, area: Rect, colors: &ThemeColors) {
    let block = Block::default()
        .title(Span::styled(
            " Settings (Press Esc/q/c to Go Back) ",
            Style::default()
                .fg(colors.cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(colors.gray));

    let mut list_items = Vec::new();

    let active_style = Style::default()
        .fg(colors.cyan)
        .add_modifier(Modifier::REVERSED);
    let normal_style = Style::default().fg(colors.text);

    // Keywords
    let kw_style = if app.settings_selected_field == SettingsField::Keywords {
        active_style
    } else {
        normal_style
    };
    let mut kw_lines = vec![Span::styled("Highlight Keywords: ", kw_style)];
    if app.settings_selected_field == SettingsField::Keywords && app.settings_edit_mode {
        if app.settings_selected_keyword_idx < app.config.highlight_keywords.len() {
            kw_lines.push(Span::styled(
                format!("(Edit): {}_", app.settings_edit_buffer),
                kw_style,
            ));
        } else {
            kw_lines.push(Span::styled(
                format!("(Add): {}_", app.settings_edit_buffer),
                kw_style,
            ));
        }
    } else {
        for (i, kw) in app.config.highlight_keywords.iter().enumerate() {
            if i == app.settings_selected_keyword_idx
                && app.settings_selected_field == SettingsField::Keywords
            {
                kw_lines.push(Span::styled(format!("[*{}*] ", kw), active_style));
            } else {
                kw_lines.push(Span::styled(format!("[{}] ", kw), normal_style));
            }
        }
        if app.settings_selected_keyword_idx == app.config.highlight_keywords.len()
            && app.settings_selected_field == SettingsField::Keywords
        {
            kw_lines.push(Span::styled("[*Add New*] ", active_style));
        } else {
            kw_lines.push(Span::styled("[Add New] ", normal_style));
        }
        if app.settings_selected_field == SettingsField::Keywords {
            kw_lines.push(Span::styled(
                " (Left/Right to Select, Enter to Edit, Del to Delete)",
                Style::default().fg(colors.gray),
            ));
        }
    }
    list_items.push(ListItem::new(Line::from(kw_lines)));

    // AI Search Prefix
    let ai_style = if app.settings_selected_field == SettingsField::AiSearchPrefix {
        active_style
    } else {
        normal_style
    };
    let mut ai_text = format!("AI Search Prefix: {:?}", app.config.ai_search_prefix);
    if app.settings_selected_field == SettingsField::AiSearchPrefix && app.settings_edit_mode {
        ai_text = format!("AI Search Prefix: {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(ai_text, ai_style)));

    // Fetch Interval Active
    let fa_style = if app.settings_selected_field == SettingsField::FetchIntervalActive {
        active_style
    } else {
        normal_style
    };
    let mut fa_text = format!(
        "Fetch Interval Active (s): {}",
        app.config.fetch_interval_active_seconds
    );
    if app.settings_selected_field == SettingsField::FetchIntervalActive && app.settings_edit_mode {
        fa_text = format!("Fetch Interval Active (s): {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(fa_text, fa_style)));

    // Fetch Interval Idle
    let fi_style = if app.settings_selected_field == SettingsField::FetchIntervalIdle {
        active_style
    } else {
        normal_style
    };
    let mut fi_text = format!(
        "Fetch Interval Idle (s): {}",
        app.config.fetch_interval_idle_seconds
    );
    if app.settings_selected_field == SettingsField::FetchIntervalIdle && app.settings_edit_mode {
        fi_text = format!("Fetch Interval Idle (s): {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(fi_text, fi_style)));

    // Active Hours Start
    let hs_style = if app.settings_selected_field == SettingsField::ActiveHoursStart {
        active_style
    } else {
        normal_style
    };
    let mut hs_text = format!(
        "Active Hours Start (0-23): {}",
        app.config.active_hours_start
    );
    if app.settings_selected_field == SettingsField::ActiveHoursStart && app.settings_edit_mode {
        hs_text = format!("Active Hours Start (0-23): {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(hs_text, hs_style)));

    // Active Hours End
    let he_style = if app.settings_selected_field == SettingsField::ActiveHoursEnd {
        active_style
    } else {
        normal_style
    };
    let mut he_text = format!("Active Hours End (0-23): {}", app.config.active_hours_end);
    if app.settings_selected_field == SettingsField::ActiveHoursEnd && app.settings_edit_mode {
        he_text = format!("Active Hours End (0-23): {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(he_text, he_style)));

    // Theme
    let th_style = if app.settings_selected_field == SettingsField::Theme {
        active_style
    } else {
        normal_style
    };
    let th_text = format!("Theme: {:?}", app.config.theme);
    list_items.push(ListItem::new(Span::styled(th_text, th_style)));

    // Manual Database Cleanup
    let cl_style = if app.settings_selected_field == SettingsField::DatabaseCleanup {
        active_style
    } else {
        normal_style
    };
    let cl_text = "Manual Database Cleanup (Press Enter to Run)";
    list_items.push(ListItem::new(Span::styled(cl_text, cl_style)));

    // Manual Database Vacuum
    let vc_style = if app.settings_selected_field == SettingsField::DatabaseVacuum {
        active_style
    } else {
        normal_style
    };
    let vc_text = "Manual Database Vacuum (Press Enter to Run)";
    list_items.push(ListItem::new(Span::styled(vc_text, vc_style)));

    // Add Google Alert
    let ga_style = if app.settings_selected_field == SettingsField::AddGoogleAlert {
        active_style
    } else {
        normal_style
    };
    let mut ga_text = "Add Google Alert (Keyword): ".to_string();
    if app.settings_selected_field == SettingsField::AddGoogleAlert && app.settings_edit_mode {
        ga_text = format!("Add Google Alert (Keyword): {}_", app.settings_edit_buffer);
    } else {
        ga_text.push_str("(Press Enter to type keyword)");
    }
    list_items.push(ListItem::new(Span::styled(ga_text, ga_style)));

    // Add Custom RSS - URL
    let url_style = if app.settings_selected_field == SettingsField::AddCustomFeedUrl {
        active_style
    } else {
        normal_style
    };
    let mut url_text = format!("Add Custom RSS - URL: {}", app.custom_feed_url);
    if app.settings_selected_field == SettingsField::AddCustomFeedUrl && app.settings_edit_mode {
        url_text = format!("Add Custom RSS - URL: {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(url_text, url_style)));

    // Add Custom RSS - Name
    let name_style = if app.settings_selected_field == SettingsField::AddCustomFeedName {
        active_style
    } else {
        normal_style
    };
    let mut name_text = format!("Add Custom RSS - Name: {}", app.custom_feed_name);
    if app.settings_selected_field == SettingsField::AddCustomFeedName && app.settings_edit_mode {
        name_text = format!("Add Custom RSS - Name: {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(name_text, name_style)));

    // Add Custom RSS - Category
    let cat_style = if app.settings_selected_field == SettingsField::AddCustomFeedCat {
        active_style
    } else {
        normal_style
    };
    let mut cat_text = format!(
        "Add Custom RSS - Category (Press Enter to Save): {}",
        app.custom_feed_cat
    );
    if app.settings_selected_field == SettingsField::AddCustomFeedCat && app.settings_edit_mode {
        cat_text = format!(
            "Add Custom RSS - Category (Press Enter to Save): {}_",
            app.settings_edit_buffer
        );
    }
    list_items.push(ListItem::new(Span::styled(cat_text, cat_style)));

    // Delete Custom Feed Selection
    let del_style = if app.settings_selected_field == SettingsField::DeleteCustomSource {
        active_style
    } else {
        normal_style
    };
    let mut del_lines = vec![Span::styled("Remove Custom Feed: ", del_style)];
    if app.custom_sources_list.is_empty() {
        del_lines.push(Span::styled(
            "(No custom feeds added yet)",
            Style::default().fg(colors.gray),
        ));
    } else {
        for (i, (_, cat, name)) in app.custom_sources_list.iter().enumerate() {
            if i == app.selected_custom_source_idx
                && app.settings_selected_field == SettingsField::DeleteCustomSource
            {
                del_lines.push(Span::styled(
                    format!("[*{} ({})*] ", name, cat),
                    active_style,
                ));
            } else {
                del_lines.push(Span::styled(format!("[{} ({})] ", name, cat), normal_style));
            }
        }
        if app.settings_selected_field == SettingsField::DeleteCustomSource {
            del_lines.push(Span::styled(
                " (Left/Right to Select, Enter/Del to Remove)",
                Style::default().fg(colors.gray),
            ));
        }
    }
    list_items.push(ListItem::new(Line::from(del_lines)));

    // AI Provider
    let prov_style = if app.settings_selected_field == SettingsField::AiProvider {
        active_style
    } else {
        normal_style
    };
    let prov_text = format!("AI Provider (Press Enter to Cycle): {:?}", app.config.ai_provider);
    list_items.push(ListItem::new(Span::styled(prov_text, prov_style)));

    // AI API Key
    let api_style = if app.settings_selected_field == SettingsField::AiApiKey {
        active_style
    } else {
        normal_style
    };
    let mut api_text = format!("AI API Key: {}", if app.config.ai_api_key.is_empty() { "Not Set".to_string() } else { "********".to_string() });
    if app.settings_selected_field == SettingsField::AiApiKey && app.settings_edit_mode {
        api_text = format!("AI API Key: {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(api_text, api_style)));

    // AI Model
    let mod_style = if app.settings_selected_field == SettingsField::AiModel {
        active_style
    } else {
        normal_style
    };
    let mut mod_text = format!("AI Model: {}", if app.config.ai_model.is_empty() { "Default".to_string() } else { app.config.ai_model.clone() });
    if app.settings_selected_field == SettingsField::AiModel && app.settings_edit_mode {
        mod_text = format!("AI Model: {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(mod_text, mod_style)));

    // AI Base URL
    let base_style = if app.settings_selected_field == SettingsField::AiBaseUrl {
        active_style
    } else {
        normal_style
    };
    let mut base_text = format!("AI Base URL: {}", if app.config.ai_base_url.is_empty() { "Default".to_string() } else { app.config.ai_base_url.clone() });
    if app.settings_selected_field == SettingsField::AiBaseUrl && app.settings_edit_mode {
        base_text = format!("AI Base URL: {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(base_text, base_style)));

    // Weather Latitude
    let lat_style = if app.settings_selected_field == SettingsField::WeatherLatitude {
        active_style
    } else {
        normal_style
    };
    let mut lat_text = format!("Weather Latitude: {}", app.config.weather_latitude);
    if app.settings_selected_field == SettingsField::WeatherLatitude && app.settings_edit_mode {
        lat_text = format!("Weather Latitude: {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(lat_text, lat_style)));

    // Weather Longitude
    let lon_style = if app.settings_selected_field == SettingsField::WeatherLongitude {
        active_style
    } else {
        normal_style
    };
    let mut lon_text = format!("Weather Longitude: {}", app.config.weather_longitude);
    if app.settings_selected_field == SettingsField::WeatherLongitude && app.settings_edit_mode {
        lon_text = format!("Weather Longitude: {}_", app.settings_edit_buffer);
    }
    list_items.push(ListItem::new(Span::styled(lon_text, lon_style)));

    let settings_chunks = if app.settings_error_msg.is_some() {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(4)])
            .split(area)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0)])
            .split(area)
    };

    let items_list = List::new(list_items)
        .block(block)
        .style(Style::default().bg(colors.bg));

    f.render_widget(items_list, settings_chunks[0]);

    if let Some(err_msg) = &app.settings_error_msg {
        let err_block = Block::default()
            .title(" Error / Validation Alert ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red))
            .border_type(BorderType::Double);
        let err_p = Paragraph::new(err_msg.as_str())
            .style(
                Style::default()
                    .fg(Color::LightRed)
                    .add_modifier(Modifier::BOLD),
            )
            .block(err_block)
            .wrap(Wrap { trim: true });
        f.render_widget(err_p, settings_chunks[1]);
    }

    if app.is_showing_help {
        draw_help_popup(f, app, colors);
    }
}

fn draw_insights_view(f: &mut Frame, app: &mut App, area: Rect, colors: &ThemeColors) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    draw_header(f, app, chunks[0], colors);

    let data_area = chunks[1];

    let block = Block::default()
        .title(" INSIGHTS & METRICS (Press Esc/q/i to Go Back) ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.cyan));

    let inner = block.inner(data_area);
    f.render_widget(block, data_area);

    if app.insights_data.is_none() {
        let p = Paragraph::new("Loading insights data...")
            .style(Style::default().fg(colors.text))
            .wrap(Wrap { trim: true });
        f.render_widget(p, inner);
        return;
    }

    let data = app.insights_data.as_ref().unwrap();

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner);

    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(cols[0]);

    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(28),
            Constraint::Percentage(38),
            Constraint::Percentage(34),
        ])
        .split(cols[1]);

    // 1. Trending Keywords
    let mut kw_lines = vec![Line::from(Span::styled(
        "Top 10 Trending Keywords in Titles:",
        Style::default()
            .fg(colors.cyan)
            .add_modifier(Modifier::BOLD),
    ))];
    if data.top_keywords.is_empty() {
        kw_lines.push(Line::from("No data."));
    } else {
        for (idx, (word, count)) in data.top_keywords.iter().enumerate() {
            kw_lines.push(Line::from(vec![
                Span::styled(
                    format!("  {:2}. ", idx + 1),
                    Style::default().fg(colors.gray),
                ),
                Span::styled(
                    word,
                    Style::default()
                        .fg(colors.text)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!(" ({}x)", count), Style::default().fg(colors.green)),
            ]));
        }
    }
    f.render_widget(
        Paragraph::new(kw_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Trending Keywords ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        left_chunks[0],
    );

    // 2. Active Sources
    let mut src_lines = vec![Line::from(Span::styled(
        "Top 5 Most Active Publishers:",
        Style::default()
            .fg(colors.cyan)
            .add_modifier(Modifier::BOLD),
    ))];
    if data.top_sources.is_empty() {
        src_lines.push(Line::from("No data."));
    } else {
        for (idx, (source, count)) in data.top_sources.iter().enumerate() {
            src_lines.push(Line::from(vec![
                Span::styled(format!("  {}. ", idx + 1), Style::default().fg(colors.gray)),
                Span::styled(source, Style::default().fg(colors.text)),
                Span::styled(
                    format!(" ({} articles)", count),
                    Style::default().fg(colors.green),
                ),
            ]));
        }
    }
    f.render_widget(
        Paragraph::new(src_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Active Sources ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        left_chunks[1],
    );

    // 3. System Status
    let health_percentage = if data.feed_health.1 > 0 {
        (data.feed_health.0 as f64 / data.feed_health.1 as f64) * 100.0
    } else {
        0.0
    };
    let health_color = if health_percentage > 90.0 {
        colors.green
    } else if health_percentage > 70.0 {
        Color::Yellow
    } else {
        Color::Red
    };
    let mut status_lines = vec![
        Line::from(vec![
            Span::styled("Feed Health: ", Style::default().fg(colors.text)),
            Span::styled(
                format!("{} / {} sources", data.feed_health.0, data.feed_health.1),
                Style::default()
                    .fg(health_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" ({:.1}%)", health_percentage),
                Style::default().fg(colors.gray),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Ingestion Rate: ", Style::default().fg(colors.text)),
            Span::styled(
                format!("~{:.1} articles/hour", data.ingestion_rate.0),
                Style::default()
                    .fg(colors.cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" ({} in 24h)", data.ingestion_rate.1),
                Style::default().fg(colors.gray),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Database Size: ", Style::default().fg(colors.text)),
            Span::styled(
                format!("{:.2} MB", data.db_size_bytes as f64 / 1024.0 / 1024.0),
                Style::default()
                    .fg(colors.cyan)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Category Share:",
            Style::default()
                .fg(colors.cyan)
                .add_modifier(Modifier::BOLD),
        )),
    ];

    if data.category_counts.is_empty() {
        status_lines.push(Line::from("  No category data."));
    } else {
        let total_articles: usize = data.category_counts.iter().map(|(_, c)| c).sum();
        for (cat, count) in data.category_counts.iter().take(4) {
            let percentage = if total_articles > 0 {
                (*count as f64 / total_articles as f64) * 100.0
            } else {
                0.0
            };
            status_lines.push(Line::from(vec![
                Span::styled(format!("  - {}: ", cat), Style::default().fg(colors.text)),
                Span::styled(
                    format!("{} articles", count),
                    Style::default().fg(colors.green),
                ),
                Span::styled(
                    format!(" ({:.1}%)", percentage),
                    Style::default().fg(colors.gray),
                ),
            ]));
        }
    }

    f.render_widget(
        Paragraph::new(status_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" System Status & Ingestion ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        right_chunks[0],
    );

    // 4. Threat Advisory & Distribution
    let dist = data.threat_distribution;
    let total: usize = dist.iter().sum();
    let index = if total > 0 {
        (dist[1] * 2 + dist[2] * 5 + dist[3] * 10) as f64 / total as f64
    } else {
        0.0
    };

    let (index_lbl, index_color) = if index < 1.0 {
        ("PEACEFUL / LOW RISK", colors.green)
    } else if index < 3.0 {
        ("MODERATE ALERT", Color::Yellow)
    } else if index < 6.0 {
        ("HIGH RISK / ACTIVE SECTOR", Color::LightRed)
    } else {
        ("CRITICAL ACTION / RED ALERT", Color::Red)
    };

    let mut threat_lines = vec![
        Line::from(vec![
            Span::styled("Threat Index: ", Style::default().fg(colors.text)),
            Span::styled(format!("{:.2} ", index), Style::default().fg(index_color).add_modifier(Modifier::BOLD)),
            Span::styled(format!("[ {} ]", index_lbl), Style::default().fg(index_color).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
    ];

    let get_threat_bar = |val: usize| -> String {
        let max_threat_val = dist.iter().max().cloned().unwrap_or(0).max(1);
        let fill_w = (val * 15 / max_threat_val).min(15);
        let mut bar = "█".repeat(fill_w);
        if fill_w < 15 {
            bar.push_str(&"░".repeat(15 - fill_w));
        }
        bar
    };

    threat_lines.push(Line::from(vec![
        Span::styled("  [CRIT] Critical | ", Style::default().fg(Color::Red)),
        Span::styled(get_threat_bar(dist[3]), Style::default().fg(Color::Red)),
        Span::styled(format!(" ({})", dist[3]), Style::default().fg(colors.gray)),
    ]));
    threat_lines.push(Line::from(vec![
        Span::styled("  [HIGH] High     | ", Style::default().fg(Color::LightRed)),
        Span::styled(get_threat_bar(dist[2]), Style::default().fg(Color::LightRed)),
        Span::styled(format!(" ({})", dist[2]), Style::default().fg(colors.gray)),
    ]));
    threat_lines.push(Line::from(vec![
        Span::styled("  [MED]  Medium   | ", Style::default().fg(Color::Yellow)),
        Span::styled(get_threat_bar(dist[1]), Style::default().fg(Color::Yellow)),
        Span::styled(format!(" ({})", dist[1]), Style::default().fg(colors.gray)),
    ]));
    threat_lines.push(Line::from(vec![
        Span::styled("  [INFO] Info     | ", Style::default().fg(colors.green)),
        Span::styled(get_threat_bar(dist[0]), Style::default().fg(colors.green)),
        Span::styled(format!(" ({})", dist[0]), Style::default().fg(colors.gray)),
    ]));

    f.render_widget(
        Paragraph::new(threat_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Threat Advisory & Distribution ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        right_chunks[1],
    );

    // 5. Hourly Distribution (24h Sparkline)
    let get_sparkline = |data: &[usize]| -> String {
        let max_val = data.iter().max().cloned().unwrap_or(0).max(1);
        let chars = [" ", " ", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
        let mut spark = String::new();
        for &val in data {
            let idx = (val * 8 / max_val).min(8);
            spark.push_str(chars[idx]);
        }
        spark
    };

    let mut peak_hour = 0;
    let mut peak_val = 0;
    for (hr, &val) in data.time_distribution.iter().enumerate() {
        if val > peak_val {
            peak_val = val;
            peak_hour = hr;
        }
    }

    let dist_lines = vec![
        Line::from(Span::styled("Hourly Distribution Index (24h):", Style::default().fg(colors.cyan).add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(vec![
            Span::styled("  [00:00] ", Style::default().fg(colors.gray)),
            Span::styled(get_sparkline(&data.time_distribution), Style::default().fg(colors.green)),
            Span::styled(" [23:00]", Style::default().fg(colors.gray)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  Peak Activity: "),
            Span::styled(format!("{:02}:00", peak_hour), Style::default().fg(colors.cyan).add_modifier(Modifier::BOLD)),
            Span::raw(format!(" ({} articles)", peak_val)),
        ]),
    ];

    f.render_widget(
        Paragraph::new(dist_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Publication Activity (24h) ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        right_chunks[2],
    );
}

fn draw_markets_view(f: &mut Frame, app: &mut App, area: Rect, colors: &ThemeColors) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    draw_header(f, app, chunks[0], colors);

    let block = Block::default()
        .title(" FINANCIAL MARKETS & PREDICTION ODDS (Press Esc/q to Go Back) ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.cyan));

    let inner = block.inner(chunks[1]);
    f.render_widget(block, chunks[1]);

    let sub_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(34),
        ])
        .split(inner);

    // Crypto prices
    let mut crypto_lines = vec![
        Line::from(Span::styled(
            "Cryptocurrency Prices (CoinGecko):",
            Style::default().fg(colors.cyan).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    if app.market_cryptos.is_empty() {
        crypto_lines.push(Line::from("Loading market prices..."));
    } else {
        for crypto in &app.market_cryptos {
            let change_color = if crypto.change_24h >= 0.0 { colors.green } else { Color::Red };
            crypto_lines.push(Line::from(vec![
                Span::styled(format!("  • {:<10} ", crypto.name), Style::default().fg(colors.text).add_modifier(Modifier::BOLD)),
                Span::styled(format!("${:<10.2} ", crypto.price_usd), Style::default().fg(colors.text)),
                Span::styled(format!("{:+.2}%", crypto.change_24h), Style::default().fg(change_color)),
            ]));
        }
    }
    f.render_widget(
        Paragraph::new(crypto_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Crypto Markets ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        sub_chunks[0],
    );

    // Stocks/Indexes
    let mut stock_lines = vec![
        Line::from(Span::styled(
            "Stock Indexes (Yahoo Finance):",
            Style::default().fg(colors.cyan).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    if app.market_stocks.is_empty() {
        stock_lines.push(Line::from("Loading stock indexes..."));
    } else {
        for stock in &app.market_stocks {
            let change_color = if stock.change_pct >= 0.0 { colors.green } else { Color::Red };
            stock_lines.push(Line::from(vec![
                Span::styled(format!("  • {:<10} ", stock.symbol), Style::default().fg(colors.text).add_modifier(Modifier::BOLD)),
                Span::styled(format!("{:<10.2} ", stock.price), Style::default().fg(colors.text)),
                Span::styled(format!("{:+.2}%", stock.change_pct), Style::default().fg(change_color)),
            ]));
        }
    }
    f.render_widget(
        Paragraph::new(stock_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Global Equity Indexes ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        sub_chunks[1],
    );

    // Polymarket Prediction odds
    let mut poly_lines = vec![
        Line::from(Span::styled(
            "Prediction Markets (Polymarket):",
            Style::default().fg(colors.cyan).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    if app.market_polymarkets.is_empty() {
        poly_lines.push(Line::from("Loading prediction markets..."));
    } else {
        for poly in &app.market_polymarkets {
            poly_lines.push(Line::from(vec![
                Span::styled(format!("  • {} ", poly.title), Style::default().fg(colors.text).add_modifier(Modifier::BOLD)),
            ]));
            poly_lines.push(Line::from(vec![
                Span::styled(format!("    Odds: {:.1}% YES", poly.probability * 100.0), Style::default().fg(colors.green)),
            ]));
            poly_lines.push(Line::from(""));
        }
    }
    f.render_widget(
        Paragraph::new(poly_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Forecasts & Sentiment ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        sub_chunks[2],
    );
}

fn draw_brief_view(f: &mut Frame, app: &mut App, area: Rect, colors: &ThemeColors) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    draw_header(f, app, chunks[0], colors);

    let block = Block::default()
        .title(" INTELLIGENCE BRIEFING & RISK ASSESSMENT (Press Esc/q to Go Back) ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.cyan));

    let inner = block.inner(chunks[1]);
    f.render_widget(block, chunks[1]);

    if app.ai_brief.is_none() {
        let p = Paragraph::new("\n  Generating AI Briefing summary and intelligence assessment...\n  This might take a few seconds if not cached.")
            .style(Style::default().fg(colors.text))
            .wrap(Wrap { trim: true });
        f.render_widget(p, inner);
        return;
    }

    let brief = app.ai_brief.as_ref().unwrap();

    let brief_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(inner);

    // AI Summary
    let mut summary_lines = vec![
        Line::from(Span::styled("AI Executive Summary:", Style::default().fg(colors.cyan).add_modifier(Modifier::BOLD))),
        Line::from(""),
    ];
    for line in brief.summary.lines() {
        summary_lines.push(Line::from(Span::styled(line, Style::default().fg(colors.text))));
    }
    f.render_widget(
        Paragraph::new(summary_lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(" Executive Briefing ")
                    .border_style(Style::default().fg(colors.gray)),
            )
            .wrap(Wrap { trim: true }),
        brief_chunks[0],
    );

    // Key threats detected
    let mut threat_lines = vec![
        Line::from(Span::styled("Key Operational Threats Identified:", Style::default().fg(colors.cyan).add_modifier(Modifier::BOLD))),
        Line::from(""),
    ];
    if brief.key_threats.is_empty() {
        threat_lines.push(Line::from("  No major operational threats identified in current feed."));
    } else {
        for (idx, threat) in brief.key_threats.iter().enumerate() {
            threat_lines.push(Line::from(vec![
                Span::styled(format!("  {:2}. ", idx + 1), Style::default().fg(colors.gray)),
                Span::styled(threat, Style::default().fg(colors.text)),
            ]));
        }
    }
    f.render_widget(
        Paragraph::new(threat_lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(" Detected Threats ")
                    .border_style(Style::default().fg(colors.gray)),
            )
            .wrap(Wrap { trim: true }),
        brief_chunks[1],
    );
}
