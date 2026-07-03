pub struct LinearRegression {
    pub intercept: f32,
    pub slope: f32,
}

impl LinearRegression {
    pub fn solve(input: &[(f32, f32)]) -> Self {
        let x_list: Vec<f32> = input.iter().map(|pairs| pairs.0).collect();
        let y_list: Vec<f32> = input.iter().map(|pairs| pairs.1).collect();

        let avg_x: f32 = x_list.iter().sum::<f32>() / x_list.len() as f32;

        let x_differences_to_average: Vec<f32> = x_list.iter().map(|value| avg_x - value).collect();
        let x_differences_to_average_squared: Vec<f32> = x_differences_to_average
            .iter()
            .map(|value| value.powi(2))
            .collect();

        let ss_xx: f32 = x_differences_to_average_squared.iter().sum();

        let avg_y = y_list.iter().sum::<f32>() / y_list.len() as f32;

        let y_differences_to_average: Vec<f32> = y_list.iter().map(|value| avg_y - value).collect();
        let x_and_y_differences_multiplied: Vec<f32> = x_differences_to_average
            .iter()
            .zip(y_differences_to_average.iter())
            .map(|(a, b)| a * b)
            .collect();

        let ss_xy: f32 = x_and_y_differences_multiplied.iter().sum();

        let slope = ss_xy / ss_xx;
        let intercept = avg_y - slope * avg_x;

        Self { intercept, slope }
    }
}
