use std::ops::RangeInclusive;

pub fn string_to_range(string: &str) -> Result<RangeInclusive<f32>, Box<dyn std::error::Error>>{
    let range = string.split('-').collect::<Vec<&str>>();
    if range.len()!=2{
        return Err("Range not valid".into());
    } 
    let min:f32 = range[0].parse().map_err(|_| "Minimum value is not a valid number")?;           
    let max:f32 = range[1].parse().map_err(|_| "Maximum value is not a valid number")?;
    if min.is_infinite() || max.is_infinite() {
        return Err("Value must be finite".into());
    }
    if min > max {
        return Err("Range not valid min must be less than max".into());
    }
    Ok(min..=max)
}
