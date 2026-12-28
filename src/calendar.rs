// Based on https://gist.github.com/diwic/5c20a283ca3a03752e1a27b0f3ebfa30
// See https://old.reddit.com/r/rust/comments/4xneq5/the_calendar_example_challenge_ii_why_eddyb_all/

use chrono::{Datelike, Duration, Local, Month, NaiveDate};
use ratatui::{
  buffer::Buffer,
  layout::{Position, Rect},
  style::{Color, Modifier, Style},
  widgets::{Block, Widget},
};

#[derive(Debug, Clone)]
pub struct Calendar<'a> {
  pub block: Option<Block<'a>>,
  pub year: i32,
  pub month: u32,
  pub style: Style,
  pub months_per_row: usize,
  pub date_style: Vec<(NaiveDate, Style)>,
  pub today_style: Style,
  pub start_on_monday: bool,
  pub title_background_color: Color,
}

impl<'a> Default for Calendar<'a> {
  fn default() -> Calendar<'a> {
    let year = Local::now().year();
    let month = Local::now().month();
    Calendar {
      block: None,
      style: Style::default(),
      months_per_row: 0,
      year,
      month,
      date_style: vec![],
      today_style: Style::default(),
      start_on_monday: false,
      title_background_color: Color::Reset,
    }
  }
}

impl<'a> Calendar<'a> {
  pub fn year(mut self, year: i32) -> Self {
    self.year = year;
    if self.year < 0 {
      self.year = 0;
    }
    self
  }

  pub fn date_style(mut self, date_style: Vec<(NaiveDate, Style)>) -> Self {
    self.date_style = date_style;
    self
  }

  pub fn today_style(mut self, today_style: Style) -> Self {
    self.today_style = today_style;
    self
  }

  pub fn months_per_row(mut self, months_per_row: usize) -> Self {
    self.months_per_row = months_per_row;
    self
  }

  pub fn start_on_monday(mut self, start_on_monday: bool) -> Self {
    self.start_on_monday = start_on_monday;
    self
  }
}

impl Widget for Calendar<'_> {
  fn render(mut self, area: Rect, buf: &mut Buffer) {
    let month_names = Self::generate_month_names();
    buf.set_style(area, self.style);

    let area = match self.block.take() {
      Some(b) => {
        let inner_area = b.inner(area);
        b.render(area, buf);
        inner_area
      }
      None => area,
    };

    if area.height < 7 {
      return;
    }

    // Only write to the buffer when the position is inside the allocated area.
    let set_string = |buf: &mut Buffer, x: u16, y: u16, s: &str, style: Style| {
      if area.contains(Position { x, y }) {
        buf.set_string(x, y, s, style);
      }
    };

    let _style = self.style;
    let today = Local::now();

    let year = self.year;
    let _month = self.month;

    let months: Vec<_> = (0..12).collect();

    let mut days: Vec<(NaiveDate, NaiveDate)> = months
      .iter()
      .map(|i| {
        let first = NaiveDate::from_ymd_opt(year, i + 1, 1).unwrap();
        (first, self.first_day_shown(first))
      })
      .collect();

    let mut start_m = 0_usize;
    if self.months_per_row > area.width as usize / 8 / 3 || self.months_per_row == 0 {
      self.months_per_row = area.width as usize / 8 / 3;
    }
    let mut y = area.y;
    y += 1;

    let x = area.x;
    let s = format!("{year:^width$}", year = year, width = area.width as usize);

    let mut new_year = 0;
    let style = Style::default().add_modifier(Modifier::UNDERLINED);
    if self.year + new_year as i32 == today.year() {
      set_string(buf, x, y, &s, self.today_style.add_modifier(Modifier::UNDERLINED));
    } else {
      set_string(buf, x, y, &s, style);
    }

    let start_x = (area.width - 3 * 7 * self.months_per_row as u16 - self.months_per_row as u16) / 2;
    y += 2;
    loop {
      let endm = std::cmp::min(start_m + self.months_per_row, 12);
      let mut x = area.x + start_x;
      for (c, d) in days.iter_mut().enumerate().take(endm).skip(start_m) {
        if c > start_m {
          x += 1;
        }
        let m = d.0.month() as usize;
        let s = format!("{:^20}", month_names[m - 1]);
        let style = Style::default().bg(self.title_background_color);
        if m == today.month() as usize && self.year + new_year as i32 == today.year() {
          set_string(buf, x, y, &s, self.today_style);
        } else {
          set_string(buf, x, y, &s, style);
        }
        x += s.len() as u16 + 1;
      }
      y += 1;
      let mut x = area.x + start_x;
      for d in days.iter_mut().take(endm).skip(start_m) {
        let _m = d.0.month() as usize;
        let style = Style::default().bg(self.title_background_color);
        let days_string = if self.start_on_monday {
          "Mo Tu We Th Fr Sa Su"
        } else {
          "Su Mo Tu We Th Fr Sa"
        };
        set_string(buf, x, y, days_string, style.add_modifier(Modifier::UNDERLINED));
        x += 21 + 1;
      }
      y += 1;
      loop {
        let mut moredays = false;
        let mut x = area.x + start_x;
        for c in start_m..endm {
          if c > start_m {
            x += 1;
          }
          let d = &mut days[c + new_year * 12];
          for _ in 0..7 {
            let s = if d.0.month() == d.1.month() {
              format!("{:>2}", d.1.day())
            } else {
              "   ".to_string()
            };
            let mut style = Style::default();
            let index = self.date_style.iter().position(|(date, _style)| d.1 == *date);
            if let Some(i) = index {
              style = self.date_style[i].1;
            }
            if d.1 == Local::now().date_naive() {
              set_string(buf, x, y, &s, self.today_style);
            } else {
              set_string(buf, x, y, &s, style);
            }
            x += 3;
            d.1 += Duration::days(1);
          }
          moredays |= d.0.month() == d.1.month() || d.1 < d.0;
        }
        y += 1;
        if !moredays {
          break;
        }
      }
      start_m += self.months_per_row;
      y += 2;
      if y + 8 > area.y + area.height {
        break;
      } else if start_m >= 12 {
        start_m = 0;
        new_year += 1;
        days.append(
          &mut months
            .iter()
            .map(|i| {
              let first = NaiveDate::from_ymd_opt(self.year + new_year as i32, i + 1, 1).unwrap();
              (first, self.first_day_shown(first))
            })
            .collect::<Vec<_>>(),
        );

        let x = area.x;
        let s = format!("{year:^width$}", year = self.year as usize + new_year, width = area.width as usize);
        let mut style = Style::default().add_modifier(Modifier::UNDERLINED);
        if self.year + new_year as i32 == today.year() {
          style = style.add_modifier(Modifier::BOLD);
        }
        set_string(buf, x, y, &s, style);
        y += 1;
      }
      y += 1;
    }
  }
}

impl<'a> Calendar<'a> {
  /// First day of the week that contains `first`, the first day of a month.
  fn first_day_shown(&self, first: NaiveDate) -> NaiveDate {
    let num_days = if self.start_on_monday {
      first.weekday().num_days_from_monday()
    } else {
      first.weekday().num_days_from_sunday()
    };
    first - Duration::days(i64::from(num_days))
  }

  fn generate_month_names() -> [&'a str; 12] {
    [
      Month::January.name(),
      Month::February.name(),
      Month::March.name(),
      Month::April.name(),
      Month::May.name(),
      Month::June.name(),
      Month::July.name(),
      Month::August.name(),
      Month::September.name(),
      Month::October.name(),
      Month::November.name(),
      Month::December.name(),
    ]
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Column (0 to 6) under which day 1 of each displayed January is drawn, one entry per year.
  fn january_first_columns(year: i32, start_on_monday: bool) -> Vec<usize> {
    let area = Rect::new(0, 0, 100, 60);
    let mut buf = Buffer::empty(area);
    Calendar::default()
      .year(year)
      .months_per_row(4)
      .start_on_monday(start_on_monday)
      .render(area, &mut buf);

    let row = |y: u16| (0..area.width).map(|x| buf[(x, y)].symbol()).collect::<String>();
    (0..area.height)
      .filter_map(|y| row(y).find("January").map(|_| y))
      .map(|y| {
        let left = row(y + 1).find(if start_on_monday { "Mo" } else { "Su" }).unwrap();
        (row(y + 2)[left..].find(" 1").unwrap()) / 3
      })
      .collect()
  }

  #[test]
  fn test_calendar_next_year_uses_first_day_of_week() {
    // 1 January 2027 is a Friday, 1 January 2028 a Saturday.
    assert_eq!(january_first_columns(2027, false), [5, 6]);
    assert_eq!(january_first_columns(2027, true), [4, 5]);
    // 1 January 2023 is a Sunday: the last column when weeks start on Monday.
    assert_eq!(january_first_columns(2022, false), [6, 0]);
    assert_eq!(january_first_columns(2022, true), [5, 6]);
  }
}
