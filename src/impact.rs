use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Impact {
    pub employees: u32,
    pub hourly_cost: f64,
    pub downtime: f64,
    pub hourly_revenue_loss: f64,
    pub recovery: f64,
    pub ransom: f64,
}
impl Default for Impact {
    fn default() -> Self {
        Self {
            employees: 25,
            hourly_cost: 750.,
            downtime: 16.,
            hourly_revenue_loss: 15000.,
            recovery: 140000.,
            ransom: 500000.,
        }
    }
}
impl Impact {
    pub fn productivity(&self) -> f64 {
        self.employees as f64 * self.hourly_cost * self.downtime
    }
    pub fn revenue(&self) -> f64 {
        self.hourly_revenue_loss * self.downtime
    }
    pub fn total(&self) -> f64 {
        self.productivity() + self.revenue() + self.recovery
    }
}
pub fn rupees(value: f64) -> String {
    let formatted = format!("{value:.2}");
    let (whole, fraction) = formatted.split_once('.').unwrap_or((&formatted, "00"));
    let mut grouped = String::new();
    for (i, digit) in whole.chars().enumerate() {
        let remaining = whole.len() - i;
        if i > 0 && remaining >= 3 && (remaining - 3) % 2 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("₹{grouped}.{fraction}")
}
