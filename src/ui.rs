//! Terminal User Interface (TUI) rendering module powered by `ratatui` and `crossterm`.

use crate::app::{App, SettingsField, ViewMode};
use crate::config::Theme;
use chrono::{TimeZone, Timelike, Utc};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
};
use std::sync::atomic::Ordering;

/// Color palette mapping container for active TUI theme.
struct ThemeColors {
    cyan: Color,
    green: Color,
    gray: Color,
    bg: Color,
    fg: Color,
    text: Color,
    bg_selected: Color,
}

impl ThemeColors {
    /// Construct ThemeColors instance matching the specified Theme enum variant.
    fn from_theme(theme: Theme) -> Self {
        match theme {
            Theme::Black => ThemeColors {
                cyan: Color::Cyan,
                green: Color::Green,
                gray: Color::Gray,
                bg: Color::Reset,
                fg: Color::Reset,
                text: Color::White,
                bg_selected: Color::Rgb(40, 44, 52),
            },
            Theme::White => ThemeColors {
                cyan: Color::Blue,
                green: Color::Green,
                gray: Color::DarkGray,
                bg: Color::White,
                fg: Color::Black,
                text: Color::Black,
                bg_selected: Color::Rgb(220, 220, 220),
            },
            Theme::DeepBlue => ThemeColors {
                cyan: Color::Rgb(0, 191, 255),
                green: Color::Rgb(144, 238, 144),
                gray: Color::Rgb(112, 128, 144),
                bg: Color::Rgb(0, 0, 128),
                fg: Color::White,
                text: Color::Rgb(240, 248, 255),
                bg_selected: Color::Rgb(25, 25, 112),
            },
            Theme::Matrix => ThemeColors {
                cyan: Color::Rgb(0, 255, 0),
                green: Color::Rgb(0, 128, 0),
                gray: Color::Rgb(0, 100, 0),
                bg: Color::Black,
                fg: Color::Green,
                text: Color::Rgb(0, 255, 0),
                bg_selected: Color::Rgb(0, 50, 0),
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

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Top header bar
            Constraint::Min(0),    // Main active view body
            Constraint::Length(1), // Bottom status help bar
        ])
        .split(f.area());

    draw_header(f, app, chunks[0], &colors);

    match app.view_mode {
        ViewMode::Main => draw_main_view(f, app, chunks[1], &colors),
        ViewMode::Reading => draw_reading_view(f, app, chunks[1], &colors),
        ViewMode::Settings => draw_settings_view(f, app, chunks[1], &colors),
        ViewMode::Brief => draw_brief_view(f, app, chunks[1], &colors),
        ViewMode::Insights => draw_insights_view(f, app, chunks[1], &colors),
        ViewMode::BossScreen => {}
    }

    draw_help_bar(f, app, chunks[2], &colors);

    if app.is_searching {
        draw_search_popup(f, app, &colors);
    } else if app.is_showing_help {
        draw_help_popup(f, app, &colors);
    }
}

/// Render Main View split screen dashboard showing news list and preview pane.
fn draw_main_view(f: &mut Frame, app: &mut App, area: Rect, colors: &ThemeColors) {
    let content_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(24), Constraint::Min(0)])
        .split(area);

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
            let display_title = item.title.trim();
            line_spans.push(Span::styled(display_title, title_style));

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
    } else if app.view_mode == ViewMode::Brief {
        " [1] Feed | [2] AI Brief | [Esc/q] back "
    } else if app.view_mode == ViewMode::Settings {
        " [j/k] navigate | [Enter] edit/run | [Esc/q/c] back | [Del] remove "
    } else if app.is_searching {
        " [Enter] search | [Esc] cancel "
    } else {
        " [1] Feed | [2] AI Brief | [/] search | [h/l] category | [i] insights | [c] settings | [t] theme | [Enter] read | [r] refresh | [H] highlights | [m] mark all read | [b] boss | [q] quit | [?] help "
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
        if keyword.trim().is_empty() {
            continue;
        }
        let kw_lower = keyword.trim().to_lowercase();
        let mut start = 0;
        while start < text_lower.len() && text_lower.is_char_boundary(start) {
            if let Some(idx) = text_lower[start..].find(&kw_lower) {
                let match_start = start + idx;
                let match_end = match_start + kw_lower.len();
                if text.is_char_boundary(match_start) && text.is_char_boundary(match_end) {
                    matches.push((match_start, match_end));
                }
                start = match_end.max(start + 1);
            } else {
                break;
            }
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
        if start > last_idx && text.is_char_boundary(last_idx) && text.is_char_boundary(start) {
            spans.push(Span::styled(&text[last_idx..start], normal_style));
        }
        if text.is_char_boundary(start) && text.is_char_boundary(end) {
            spans.push(Span::styled(&text[start..end], highlight_style));
        }
        last_idx = end;
    }
    if last_idx < text.len() && text.is_char_boundary(last_idx) {
        spans.push(Span::styled(&text[last_idx..], normal_style));
    }
    if spans.is_empty() {
        spans.push(Span::styled(text, normal_style));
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
            .scroll((app.reading_scroll, 0)),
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

/// Render Settings View configuration panel for core parameters, DB maintenance, and AI provider fields.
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

    let settings_chunks = if app.settings_error_msg.is_some() || app.settings_success_msg.is_some()
    {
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

    let main_area = settings_chunks[0];
    f.render_widget(block, main_area);

    // Get inner area to avoid border overlap
    let inner_area = Block::default().borders(Borders::ALL).inner(main_area);

    // Split into 2 columns (50% left, 50% right)
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner_area);

    // Left Column: Core Parameters & Feeds
    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8), // Core Parameters
            Constraint::Length(6), // P2P & DB Actions
            Constraint::Min(0),    // Custom Feed Manager
        ])
        .split(columns[0]);

    // Right Column: Highlight, Filter, and AI Config
    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30), // Highlight Keywords
            Constraint::Percentage(30), // Filter Keywords
            Constraint::Min(0),         // AI Briefing & Weather Location
        ])
        .split(columns[1]);

    let active_style = Style::default()
        .fg(colors.cyan)
        .add_modifier(Modifier::BOLD);
    let normal_style = Style::default().fg(colors.text);

    let get_style = |field: SettingsField, current: SettingsField| {
        if field == current {
            active_style
        } else {
            normal_style
        }
    };

    // 1. Core Parameters Block (Left Column)
    let mut core_lines = Vec::new();

    let active_interval_style = get_style(
        SettingsField::FetchIntervalActive,
        app.settings_selected_field,
    );
    let active_interval_text = if app.settings_selected_field == SettingsField::FetchIntervalActive
        && app.settings_edit_mode
    {
        format!("  • Fetch Interval Active: {}s_", app.settings_edit_buffer)
    } else {
        format!(
            "  • Fetch Interval Active: {}s",
            app.config.fetch_interval_active_seconds
        )
    };
    core_lines.push(Line::from(Span::styled(
        active_interval_text,
        active_interval_style,
    )));

    let idle_interval_style = get_style(
        SettingsField::FetchIntervalIdle,
        app.settings_selected_field,
    );
    let idle_interval_text = if app.settings_selected_field == SettingsField::FetchIntervalIdle
        && app.settings_edit_mode
    {
        format!("  • Fetch Interval Idle: {}s_", app.settings_edit_buffer)
    } else {
        format!(
            "  • Fetch Interval Idle: {}s",
            app.config.fetch_interval_idle_seconds
        )
    };
    core_lines.push(Line::from(Span::styled(
        idle_interval_text,
        idle_interval_style,
    )));

    let start_style = get_style(
        SettingsField::ActiveHoursStart,
        app.settings_selected_field,
    );
    let end_style = get_style(SettingsField::ActiveHoursEnd, app.settings_selected_field);
    core_lines.push(Line::from(vec![
        Span::styled(
            format!(
                "  • Active Hours Window        : {:02}:00 ",
                app.config.active_hours_start
            ),
            start_style,
        ),
        Span::styled("to ", Style::default().fg(colors.gray)),
        Span::styled(
            format!("{:02}:00", app.config.active_hours_end),
            end_style,
        ),
    ]));

    let theme_style = get_style(SettingsField::Theme, app.settings_selected_field);
    core_lines.push(Line::from(Span::styled(
        format!(
            "  • UI Color Theme (Enter to Toggle): {:?}",
            app.config.theme
        ),
        theme_style,
    )));

    f.render_widget(
        Paragraph::new(core_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Core Engine Parameters ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        left_chunks[0],
    );

    // 2. DB Actions Block (Left Column)
    let mut db_lines = Vec::new();

    let cleanup_style = get_style(SettingsField::DatabaseCleanup, app.settings_selected_field);
    db_lines.push(Line::from(Span::styled(
        "  • Database Retention Cleanup  -> Deletes news older than policy (reclaims WAL space)",
        cleanup_style,
    )));

    let vacuum_style = get_style(SettingsField::DatabaseVacuum, app.settings_selected_field);
    db_lines.push(Line::from(Span::styled(
        "  • Database Vacuum & Compact   -> Reclaims unused disk space (shrinks news.db file)",
        vacuum_style,
    )));

    let clear_style = get_style(SettingsField::DatabaseClear, app.settings_selected_field);
    let clear_text = if app.settings_confirm_clear_db {
        "  • [ CONFIRM CLEAR? Press Enter Again to Delete ALL News, Esc to Cancel ]"
    } else {
        "  • Clear / Delete All News     -> Completely empties database & search index"
    };
    let clear_color_style = if app.settings_confirm_clear_db {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else {
        clear_style
    };
    db_lines.push(Line::from(Span::styled(clear_text, clear_color_style)));

    f.render_widget(
        Paragraph::new(db_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Database Optimization ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        left_chunks[1],
    );

    // 3. Custom Feed Manager Block (Left Column)
    let mut feed_lines = Vec::new();

    let ga_style = get_style(SettingsField::AddGoogleAlert, app.settings_selected_field);
    let ga_text =
        if app.settings_selected_field == SettingsField::AddGoogleAlert && app.settings_edit_mode {
            format!("  • Google Alert Query: {}_", app.settings_edit_buffer)
        } else {
            "  • Add Google Alert (Press Enter to type query)".to_string()
        };
    feed_lines.push(Line::from(Span::styled(ga_text, ga_style)));

    let curl_style = get_style(SettingsField::AddCustomFeedUrl, app.settings_selected_field);
    let curl_text = if app.settings_selected_field == SettingsField::AddCustomFeedUrl
        && app.settings_edit_mode
    {
        format!("  • RSS URL: {}_", app.settings_edit_buffer)
    } else {
        format!("  • RSS URL: {}", app.custom_feed_url)
    };
    feed_lines.push(Line::from(Span::styled(curl_text, curl_style)));

    let cname_style = get_style(
        SettingsField::AddCustomFeedName,
        app.settings_selected_field,
    );
    let cname_text = if app.settings_selected_field == SettingsField::AddCustomFeedName
        && app.settings_edit_mode
    {
        format!("  • RSS Name: {}_", app.settings_edit_buffer)
    } else {
        format!("  • RSS Name: {}", app.custom_feed_name)
    };
    feed_lines.push(Line::from(Span::styled(cname_text, cname_style)));

    let ccat_style = get_style(SettingsField::AddCustomFeedCat, app.settings_selected_field);
    let ccat_text = if app.settings_selected_field == SettingsField::AddCustomFeedCat
        && app.settings_edit_mode
    {
        format!(
            "  • RSS Category (Enter to Save): {}_",
            app.settings_edit_buffer
        )
    } else {
        format!("  • RSS Category (Enter to Save): {}", app.custom_feed_cat)
    };
    feed_lines.push(Line::from(Span::styled(ccat_text, ccat_style)));

    feed_lines.push(Line::from(""));

    let del_style = get_style(
        SettingsField::DeleteCustomSource,
        app.settings_selected_field,
    );
    let mut del_spans = vec![Span::styled("  • Remove Custom Feed: ", del_style)];
    if app.custom_sources_list.is_empty() {
        del_spans.push(Span::styled(
            "(No custom feeds added yet)",
            Style::default().fg(colors.gray),
        ));
    } else {
        for (i, (_, cat, name)) in app.custom_sources_list.iter().enumerate() {
            if i == app.selected_custom_source_idx
                && app.settings_selected_field == SettingsField::DeleteCustomSource
            {
                del_spans.push(Span::styled(
                    format!("[*{} ({})*] ", name, cat),
                    Style::default()
                        .fg(colors.cyan)
                        .add_modifier(Modifier::REVERSED),
                ));
            } else {
                del_spans.push(Span::styled(
                    format!("[{} ({})] ", name, cat),
                    Style::default().fg(colors.text),
                ));
            }
        }
        if app.settings_selected_field == SettingsField::DeleteCustomSource {
            del_spans.push(Span::styled(
                " (Left/Right to Select, Enter/Del to Remove)",
                Style::default().fg(colors.gray),
            ));
        }
    }
    feed_lines.push(Line::from(del_spans));

    f.render_widget(
        Paragraph::new(feed_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Custom Feed Manager ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        left_chunks[2],
    );

    // 4. Highlight Keywords (Right Column)
    let mut kw_spans = vec![Span::styled(
        "Highlight Keywords:\n\n",
        get_style(SettingsField::Keywords, app.settings_selected_field),
    )];
    if app.settings_selected_field == SettingsField::Keywords && app.settings_edit_mode {
        if app.settings_selected_keyword_idx < app.config.highlight_keywords.len() {
            kw_spans.push(Span::styled(
                format!("(Edit): {}_", app.settings_edit_buffer),
                Style::default().fg(colors.cyan),
            ));
        } else {
            kw_spans.push(Span::styled(
                format!("(Add): {}_", app.settings_edit_buffer),
                Style::default().fg(colors.cyan),
            ));
        }
    } else {
        for (i, kw) in app.config.highlight_keywords.iter().enumerate() {
            if i == app.settings_selected_keyword_idx
                && app.settings_selected_field == SettingsField::Keywords
            {
                kw_spans.push(Span::styled(
                    format!("[*{}*] ", kw),
                    Style::default()
                        .fg(colors.cyan)
                        .add_modifier(Modifier::REVERSED),
                ));
            } else {
                kw_spans.push(Span::styled(
                    format!("[{}] ", kw),
                    Style::default().fg(colors.text),
                ));
            }
        }
        if app.settings_selected_keyword_idx == app.config.highlight_keywords.len()
            && app.settings_selected_field == SettingsField::Keywords
        {
            kw_spans.push(Span::styled(
                "[*Add New*] ",
                Style::default()
                    .fg(colors.cyan)
                    .add_modifier(Modifier::REVERSED),
            ));
        } else {
            kw_spans.push(Span::styled("[Add New] ", Style::default().fg(colors.gray)));
        }
    }

    f.render_widget(
        Paragraph::new(Line::from(kw_spans))
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(" Highlight Keywords (Colored Red in Feed) ")
                    .border_style(if app.settings_selected_field == SettingsField::Keywords {
                        Style::default().fg(colors.cyan)
                    } else {
                        Style::default().fg(colors.gray)
                    }),
            ),
        right_chunks[0],
    );

    // 5. Filter Keywords (Right Column)
    let mut filter_spans = vec![Span::styled(
        "Filter Keywords:\n\n",
        get_style(SettingsField::FilterKeywords, app.settings_selected_field),
    )];
    if app.settings_selected_field == SettingsField::FilterKeywords && app.settings_edit_mode {
        if app.settings_selected_filter_keyword_idx < app.config.filter_keywords.len() {
            filter_spans.push(Span::styled(
                format!("(Edit): {}_", app.settings_edit_buffer),
                Style::default().fg(colors.cyan),
            ));
        } else {
            filter_spans.push(Span::styled(
                format!("(Add): {}_", app.settings_edit_buffer),
                Style::default().fg(colors.cyan),
            ));
        }
    } else {
        for (i, kw) in app.config.filter_keywords.iter().enumerate() {
            if i == app.settings_selected_filter_keyword_idx
                && app.settings_selected_field == SettingsField::FilterKeywords
            {
                filter_spans.push(Span::styled(
                    format!("[*{}*] ", kw),
                    Style::default()
                        .fg(colors.cyan)
                        .add_modifier(Modifier::REVERSED),
                ));
            } else {
                filter_spans.push(Span::styled(
                    format!("[{}] ", kw),
                    Style::default().fg(colors.text),
                ));
            }
        }
        if app.settings_selected_filter_keyword_idx == app.config.filter_keywords.len()
            && app.settings_selected_field == SettingsField::FilterKeywords
        {
            filter_spans.push(Span::styled(
                "[*Add New*] ",
                Style::default()
                    .fg(colors.cyan)
                    .add_modifier(Modifier::REVERSED),
            ));
        } else {
            filter_spans.push(Span::styled("[Add New] ", Style::default().fg(colors.gray)));
        }
    }

    f.render_widget(
        Paragraph::new(Line::from(filter_spans))
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(" Ad/Spam Filtering Keywords (Silently Discarded) ")
                    .border_style(
                        if app.settings_selected_field == SettingsField::FilterKeywords {
                            Style::default().fg(colors.cyan)
                        } else {
                            Style::default().fg(colors.gray)
                        },
                    ),
            ),
        right_chunks[1],
    );

    // 6. AI Briefing & Weather Location (Right Column)
    let mut ai_lines = Vec::new();

    let ad_filt_style = get_style(SettingsField::AdFilterEnabled, app.settings_selected_field);
    ai_lines.push(Line::from(Span::styled(
        format!(
            "  • Spam Ingestion Filter (Enter to Toggle): {}",
            if app.config.ad_filter_enabled {
                "ENABLED (stealthy block)"
            } else {
                "DISABLED"
            }
        ),
        ad_filt_style,
    )));

    let provider_style = get_style(SettingsField::AiProvider, app.settings_selected_field);
    ai_lines.push(Line::from(Span::styled(
        format!(
            "  • AI Provider (Enter to Cycle): {:?}",
            app.config.ai_provider
        ),
        provider_style,
    )));

    let key_style = get_style(SettingsField::AiApiKey, app.settings_selected_field);
    let key_text =
        if app.settings_selected_field == SettingsField::AiApiKey && app.settings_edit_mode {
            format!("  • AI API Key: {}_", app.settings_edit_buffer)
        } else {
            format!(
                "  • AI API Key: {}",
                if app.config.ai_api_key.is_empty() {
                    "Not Set".to_string()
                } else {
                    "******** [Masked]".to_string()
                }
            )
        };
    ai_lines.push(Line::from(Span::styled(key_text, key_style)));

    let model_style = get_style(SettingsField::AiModel, app.settings_selected_field);
    let model_text =
        if app.settings_selected_field == SettingsField::AiModel && app.settings_edit_mode {
            format!("  • AI Model: {}_", app.settings_edit_buffer)
        } else {
            format!(
                "  • AI Model: {}",
                if app.config.ai_model.is_empty() {
                    "Default".to_string()
                } else {
                    app.config.ai_model.clone()
                }
            )
        };
    ai_lines.push(Line::from(Span::styled(model_text, model_style)));

    let base_style = get_style(SettingsField::AiBaseUrl, app.settings_selected_field);
    let base_text =
        if app.settings_selected_field == SettingsField::AiBaseUrl && app.settings_edit_mode {
            format!("  • AI Base URL: {}_", app.settings_edit_buffer)
        } else {
            format!(
                "  • AI Base URL: {}",
                if app.config.ai_base_url.is_empty() {
                    "Default".to_string()
                } else {
                    app.config.ai_base_url.clone()
                }
            )
        };
    ai_lines.push(Line::from(Span::styled(base_text, base_style)));

    let lat_style = get_style(SettingsField::WeatherLatitude, app.settings_selected_field);
    let lat_text = if app.settings_selected_field == SettingsField::WeatherLatitude
        && app.settings_edit_mode
    {
        format!("  • Lat: {}_", app.settings_edit_buffer)
    } else {
        format!("  • Lat: {}", app.config.weather_latitude)
    };
    let lon_style = get_style(SettingsField::WeatherLongitude, app.settings_selected_field);
    let lon_text = if app.settings_selected_field == SettingsField::WeatherLongitude
        && app.settings_edit_mode
    {
        format!("  • Lon: {}_", app.settings_edit_buffer)
    } else {
        format!("  • Lon: {}", app.config.weather_longitude)
    };
    ai_lines.push(Line::from(vec![
        Span::styled(lat_text, lat_style),
        Span::raw("  "),
        Span::styled(lon_text, lon_style),
    ]));

    f.render_widget(
        Paragraph::new(ai_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" AI Briefing & Weather Coordinates ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        right_chunks[2],
    );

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
    } else if let Some(success_msg) = &app.settings_success_msg {
        let success_block = Block::default()
            .title(" Success / Operation Feedback ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Green))
            .border_type(BorderType::Double);
        let success_p = Paragraph::new(success_msg.as_str())
            .style(
                Style::default()
                    .fg(Color::LightGreen)
                    .add_modifier(Modifier::BOLD),
            )
            .block(success_block)
            .wrap(Wrap { trim: true });
        f.render_widget(success_p, settings_chunks[1]);
    }
}

fn draw_insights_view(f: &mut Frame, app: &mut App, area: Rect, colors: &ThemeColors) {
    let block = Block::default()
        .title(" INSIGHTS & METRICS (Press Esc/q/i to Go Back) ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.cyan));

    let inner = block.inner(area);
    f.render_widget(block, area);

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
            Constraint::Percentage(65), // System Status & Ingestion Share (Progress Bars)
            Constraint::Percentage(35), // Network Diagnostics & Peer Topology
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

    // 3. System Status (Progress Bars)
    let mut status_lines = Vec::new();

    status_lines.push(Line::from(vec![
        Span::styled("Ingestion Rate: ", Style::default().fg(colors.fg)),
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
    ]));

    status_lines.push(Line::from(vec![
        Span::styled("Database Size:  ", Style::default().fg(colors.fg)),
        Span::styled(
            format!("{:.2} MB", data.db_size_bytes as f64 / 1024.0 / 1024.0),
            Style::default()
                .fg(colors.cyan)
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    status_lines.push(Line::from(""));

    let healthy_count = data.feed_health.0;
    let total_count = data.feed_health.1;
    let health_percentage = if total_count > 0 {
        (healthy_count as f64 / total_count as f64) * 100.0
    } else {
        100.0
    };
    let health_color = if health_percentage > 90.0 {
        colors.green
    } else if health_percentage > 70.0 {
        Color::Yellow
    } else {
        Color::Red
    };

    let fill_w = ((health_percentage / 5.0).round() as usize).min(20); // out of 20 chars
    let bar = format!("{}{}", "█".repeat(fill_w), "░".repeat(20 - fill_w));

    status_lines.push(Line::from(vec![
        Span::styled("Feed Health:    ", Style::default().fg(colors.fg)),
        Span::styled(bar, Style::default().fg(health_color)),
        Span::styled(
            format!(
                " {:.1}% ({}/{})",
                health_percentage, healthy_count, total_count
            ),
            Style::default().fg(colors.fg),
        ),
    ]));
    status_lines.push(Line::from(""));

    status_lines.push(Line::from(Span::styled(
        "Category Share Index:",
        Style::default()
            .fg(colors.cyan)
            .add_modifier(Modifier::BOLD),
    )));

    if data.category_counts.is_empty() {
        status_lines.push(Line::from("  No category data."));
    } else {
        let total_articles: usize = data.category_counts.iter().map(|(_, c)| c).sum();
        for (cat, count) in data.category_counts.iter().take(3) {
            let percentage = if total_articles > 0 {
                (*count as f64 / total_articles as f64) * 100.0
            } else {
                0.0
            };
            let cat_w = (percentage / 5.0).round() as usize;
            let cat_bar = format!("{}{}", "█".repeat(cat_w), "░".repeat(20 - cat_w));
            status_lines.push(Line::from(vec![
                Span::styled(format!("  {:<12} ", cat), Style::default().fg(colors.text)),
                Span::styled(cat_bar, Style::default().fg(colors.green)),
                Span::styled(
                    format!(" {:.1}% ({})", percentage, count),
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

    // 4. Network & Local Diagnostics
    let mut net_lines = Vec::new();

    net_lines.push(Line::from(vec![
        Span::styled("Network Type:  ", Style::default().fg(colors.text)),
        Span::styled(
            "Solo / Standalone Mode",
            Style::default()
                .fg(colors.cyan)
                .add_modifier(Modifier::BOLD),
        ),
    ]));

    net_lines.push(Line::from(vec![
        Span::styled("Node IP:       ", Style::default().fg(colors.text)),
        Span::styled(&data.local_ip, Style::default().fg(colors.text)),
        Span::styled(
            format!(" ({})", data.network_type),
            Style::default().fg(colors.gray),
        ),
    ]));

    let lat_color = if data.average_latency_ms < 500 {
        colors.green
    } else if data.average_latency_ms < 1500 {
        Color::Yellow
    } else {
        Color::Red
    };
    net_lines.push(Line::from(vec![
        Span::styled("Avg Latency:   ", Style::default().fg(colors.text)),
        Span::styled(
            format!("{} ms", data.average_latency_ms),
            Style::default().fg(lat_color).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " (millisecond-accuracy HTTP round-trip)",
            Style::default().fg(colors.gray),
        ),
    ]));

    f.render_widget(
        Paragraph::new(net_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Network & Local Diagnostics ")
                .border_style(Style::default().fg(colors.gray)),
        ),
        right_chunks[1],
    );
}

fn draw_brief_view(f: &mut Frame, app: &mut App, area: Rect, colors: &ThemeColors) {
    let block = Block::default()
        .title(" INTELLIGENCE BRIEFING & RISK ASSESSMENT (Press Esc/q to Go Back) ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(colors.cyan));

    let inner = block.inner(area);
    f.render_widget(block, area);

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
        Line::from(Span::styled(
            "AI Executive Summary:",
            Style::default()
                .fg(colors.cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    for line in brief.summary.lines() {
        summary_lines.push(Line::from(Span::styled(
            line,
            Style::default().fg(colors.text),
        )));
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
        Line::from(Span::styled(
            "Key Operational Threats Identified:",
            Style::default()
                .fg(colors.cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    if brief.key_threats.is_empty() {
        threat_lines.push(Line::from(
            "  No major operational threats identified in current feed.",
        ));
    } else {
        for (idx, threat) in brief.key_threats.iter().enumerate() {
            threat_lines.push(Line::from(vec![
                Span::styled(
                    format!("  {:2}. ", idx + 1),
                    Style::default().fg(colors.gray),
                ),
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

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;
    use std::sync::Arc;
    use tempfile::tempdir;
    use crate::config::Config;
    use crate::db::{Db, NewsItem};

    #[test]
    fn test_theme_colors_from_theme() {
        let black = ThemeColors::from_theme(Theme::Black);
        assert_eq!(black.bg, Color::Reset);

        let white = ThemeColors::from_theme(Theme::White);
        assert_eq!(white.bg, Color::White);

        let deep_blue = ThemeColors::from_theme(Theme::DeepBlue);
        assert_eq!(deep_blue.bg, Color::Rgb(0, 0, 128));

        let matrix = ThemeColors::from_theme(Theme::Matrix);
        assert_eq!(matrix.bg, Color::Black);
    }

    #[test]
    fn test_extract_summary() {
        let desc = "Indonesian tech ecosystem is booming in 2026! High speed AI algorithms are handling real-time data processing. Financial markets report historic gains across sectors.";
        let summary = extract_summary(desc);
        assert!(!summary.is_empty());
        assert!(summary.len() <= 3);

        let empty_summary = extract_summary("short");
        assert!(empty_summary.is_empty());
    }

    #[test]
    fn test_highlight_line() {
        let text = "Breaking: Rust language 1.90 released today.";
        let keywords = vec!["Rust".to_string(), "today".to_string()];
        let normal_style = Style::default().fg(Color::White);
        let highlight_style = Style::default().fg(Color::Yellow);

        let spans = highlight_line(text, &keywords, normal_style, highlight_style);
        assert!(spans.len() >= 3);

        let no_match_spans = highlight_line(text, &[], normal_style, highlight_style);
        assert_eq!(no_match_spans.len(), 1);
    }

    #[test]
    fn test_centered_rect() {
        let parent = Rect::new(0, 0, 100, 100);
        let centered = centered_rect(60, 40, parent);
        assert_eq!(centered.width, 60);
        assert_eq!(centered.height, 40);
        assert_eq!(centered.x, 20);
        assert_eq!(centered.y, 30);
    }

    #[test]
    fn test_ui_draw_renders_all_views_without_panic() {
        let backend = TestBackend::new(120, 40);
        let mut terminal = Terminal::new(backend).expect("Failed to create TestBackend terminal");
        let tmp = tempdir().expect("Failed to create temp dir");
        let db_path = tmp.path().join("ui_test.db");
        let db = Arc::new(Db::new(&db_path).expect("Failed to open db"));
        let config = Config::default();

        let mut app = App::new(db.clone(), config);

        // Add mock news item
        let item = NewsItem {
            url: "https://example.com/ui-test".to_string(),
            title: "UI Test News Title".to_string(),
            description: Some("This is a test description for UI rendering test.".to_string()),
            category: "Technology".to_string(),
            timestamp: 1700000000,
            source: "Test Source".to_string(),
            formatted_time: "12:00".to_string(),
            formatted_source: "[Test]".to_string(),
            read: false,
        };
        db.insert_items(&[item]).unwrap();
        app.items = vec![db.get_latest_items(10, None, None, None).unwrap().remove(0)];

        // Test Main View
        app.view_mode = ViewMode::Main;
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        // Test Reading View
        app.view_mode = ViewMode::Reading;
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        // Test Settings View
        app.view_mode = ViewMode::Settings;
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        // Test Insights View
        app.view_mode = ViewMode::Insights;
        app.load_insights_data();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        // Test Brief View
        app.view_mode = ViewMode::Brief;
        app.ai_brief = Some(crate::intel::Brief {
            summary: "AI Summary Test".to_string(),
            key_threats: vec!["Threat 1".to_string()],
            generated_at: 1700000000,
        });
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        // Test Search Popup Overlay
        app.view_mode = ViewMode::Main;
        app.is_searching = true;
        app.search_query = "Rust".to_string();
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        // Test Help Popup Overlay
        app.is_searching = false;
        app.is_showing_help = true;
        terminal.draw(|f| draw(f, &mut app)).unwrap();

        // Test Boss Mode
        app.is_showing_help = false;
        app.boss_mode = true;
        terminal.draw(|f| draw(f, &mut app)).unwrap();
    }
}
