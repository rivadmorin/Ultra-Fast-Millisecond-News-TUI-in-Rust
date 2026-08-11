//! Live weather fetching module querying Open-Meteo REST API for local temperature and meteorological metrics.

use anyhow::Result;
use serde::Deserialize;
use std::time::Duration;

/// Raw deserialized payload containing current weather metrics from the Open-Meteo API.
#[derive(Debug, Clone, Deserialize)]
pub struct CurrentWeatherRaw {
    pub temperature_2m: f64,
    pub relative_humidity_2m: i64,
    pub apparent_temperature: f64,
    pub is_day: i64,
    pub weather_code: i64,
    pub wind_speed_10m: f64,
    pub wind_direction_10m: i64,
}

/// Raw JSON API response wrapper struct deserialized from Open-Meteo REST service.
#[derive(Debug, Clone, Deserialize)]
pub struct WeatherResponseRaw {
    pub current: CurrentWeatherRaw,
}

/// A processed and formatted weather model ready for UI rendering.
/// Contains converted string values like emojis and compass directions.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct CurrentWeather {
    pub temp_c: f64,
    pub feels_like_c: f64,
    pub humidity: i64,
    pub wind_speed_kmh: f64,
    pub wind_dir: String,
    pub description: String,
    pub icon: String,
    pub is_day: bool,
}

/// Wrapper struct for overall weather data returned by the fetcher.
#[derive(Debug, Clone)]
pub struct WeatherData {
    pub current: CurrentWeather,
}

/// Converts a WMO (World Meteorological Organization) weather code into a representative emoji and description string.
/// Adjusts the returned emoji based on whether it is day or night (e.g., Sun vs Moon for clear skies).
pub fn wmo_code_to_emoji(code: i64, is_day: bool) -> (String, String) {
    match code {
        0 => {
            if is_day {
                ("☀️".to_string(), "Clear sky".to_string())
            } else {
                ("🌙".to_string(), "Clear night".to_string())
            }
        }
        1 => ("🌤️".to_string(), "Mainly clear".to_string()),
        2 => ("⛅".to_string(), "Partly cloudy".to_string()),
        3 => ("☁️".to_string(), "Overcast".to_string()),
        45..=48 => ("🌫️".to_string(), "Fog".to_string()),
        51..=57 => ("🌦️".to_string(), "Drizzle".to_string()),
        61..=67 => ("🌧️".to_string(), "Rain".to_string()),
        71..=77 => ("❄️".to_string(), "Snow".to_string()),
        80..=82 => ("🌦️".to_string(), "Rain showers".to_string()),
        95 => ("⛈️".to_string(), "Thunderstorm".to_string()),
        96..=99 => ("⛈️".to_string(), "Thunderstorm with hail".to_string()),
        _ => ("🌡️".to_string(), "Unknown".to_string()),
    }
}

/// Converts wind direction in degrees (0-360) to a standard 8-wind compass rose string (e.g., "N", "NE").
pub fn wind_direction_str(deg: i64) -> String {
    let dirs = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    // Add 22.5 degrees (integer approx 22) to shift sectors so that North is centered around 0/360.
    // Dividing by 45 maps the 360 degrees into 8 distinct compass sectors.
    let idx = (((deg + 22) % 360) / 45) as usize;
    if idx < dirs.len() {
        dirs[idx].to_string()
    } else {
        "N".to_string()
    }
}

/// Fetches current weather data for a given coordinate pair (latitude, longitude) from the Open-Meteo API.
/// Converts the raw metrics into a structured UI format, including emoji icons and compass directions.
/// Returns the processed `WeatherData` on success.
pub async fn fetch_weather(lat: f64, lon: f64) -> Result<WeatherData> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.4}&longitude={:.4}&current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,weather_code,wind_speed_10m,wind_direction_10m",
        lat, lon
    );
    let res = client
        .get(&url)
        .header("User-Agent", "live-news-tui")
        .send()
        .await?
        .json::<WeatherResponseRaw>()
        .await?;

    let c = res.current;
    let is_day = c.is_day == 1;
    let (icon, description) = wmo_code_to_emoji(c.weather_code, is_day);
    let wind_dir = wind_direction_str(c.wind_direction_10m);

    Ok(WeatherData {
        current: CurrentWeather {
            temp_c: c.temperature_2m,
            feels_like_c: c.apparent_temperature,
            humidity: c.relative_humidity_2m,
            wind_speed_kmh: c.wind_speed_10m,
            wind_dir,
            description,
            icon,
            is_day,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wmo_code_to_emoji() {
        let (icon_day, desc_day) = wmo_code_to_emoji(0, true);
        assert_eq!(icon_day, "☀️");
        assert_eq!(desc_day, "Clear sky");

        let (icon_night, desc_night) = wmo_code_to_emoji(0, false);
        assert_eq!(icon_night, "🌙");
        assert_eq!(desc_night, "Clear night");

        let (rain_icon, _) = wmo_code_to_emoji(61, true);
        assert_eq!(rain_icon, "🌧️");

        let (storm_icon, _) = wmo_code_to_emoji(95, true);
        assert_eq!(storm_icon, "⛈️");
    }

    #[test]
    fn test_wind_direction_str() {
        assert_eq!(wind_direction_str(0), "N");
        assert_eq!(wind_direction_str(90), "E");
        assert_eq!(wind_direction_str(180), "S");
        assert_eq!(wind_direction_str(270), "W");
        assert_eq!(wind_direction_str(45), "NE");
    }

    #[test]
    fn test_weather_json_deserialization() {
        let json_str = r#"{
            "current": {
                "temperature_2m": 28.5,
                "relative_humidity_2m": 75,
                "apparent_temperature": 31.0,
                "is_day": 1,
                "weather_code": 0,
                "wind_speed_10m": 12.4,
                "wind_direction_10m": 90
            }
        }"#;

        let res: WeatherResponseRaw = serde_json::from_str(json_str).unwrap();
        assert_eq!(res.current.temperature_2m, 28.5);
        assert_eq!(res.current.relative_humidity_2m, 75);
        assert_eq!(res.current.is_day, 1);
    }
}
