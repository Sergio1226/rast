pub fn get_random_number(range:std::ops::RangeInclusive<f32>) -> f32 {
    rand::random_range(range)
}

pub fn get_random() -> f64 {
    rand::random()
}