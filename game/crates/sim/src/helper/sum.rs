/// The sum of some numbers, whatever order they come in: from the smallest to the
/// largest, since adding in another order can round to another sum.
pub fn sum_in_order(numbers: impl IntoIterator<Item = f32>) -> f32 {
    let mut numbers: Vec<f32> = numbers.into_iter().collect();
    numbers.sort_by(f32::total_cmp);
    numbers.iter().sum()
}
