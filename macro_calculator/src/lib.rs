extern crate json;

use json::JsonValue;

pub struct Food {
    pub name: String,
    pub calories: [String; 2],
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}

fn parse_calories(calories: &str) -> f64 {
    if calories.ends_with("kcal") {
        calories.trim_end_matches("kcal").parse::<f64>().unwrap_or(0.0)
    } else if calories.ends_with("kJ") {
        let kj = calories.trim_end_matches("kJ").parse::<f64>().unwrap_or(0.0);
        kj / 4.184 
    } else {
        0.0
    }
}

fn round_to_two_decimal_places(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

pub fn calculate_macros(foods: Vec<Food>) -> JsonValue {
    let mut total_calories = 0.0;
    let mut total_carbs = 0.0;
    let mut total_proteins = 0.0;
    let mut total_fats = 0.0;

    for food in foods {
        let calories_per_portion = parse_calories(&food.calories[1]);
        total_calories += calories_per_portion * food.nbr_of_portions;
        total_carbs += food.carbs * food.nbr_of_portions;
        total_proteins += food.proteins * food.nbr_of_portions;
        total_fats += food.fats * food.nbr_of_portions;
    }

    let json_result = object! {
        "cals" => round_to_two_decimal_places(total_calories),
        "carbs" => round_to_two_decimal_places(total_carbs),
        "proteins" => round_to_two_decimal_places(total_proteins),
        "fats" => round_to_two_decimal_places(total_fats)
    };

    json_result
}
