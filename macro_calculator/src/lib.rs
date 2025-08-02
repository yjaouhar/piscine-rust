// use json::*;

pub struct Food {
    pub name: String,
    pub calories: (String, String),
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}

pub fn calculate_macros(foods: &[Food]) -> json::JsonValue {
    let mut json = json::JsonValue::new_object();
    json["cals"] = (0.0).into();
    json["carbs"] = (0.0).into();
    json["proteins"] = (0.0).into();
    json["fats"] = (0.0).into();

    for i in foods {
        json["cals"] =
            (((json["cals"].as_f64().unwrap_or(0.0) + (i.proteins * i.nbr_of_portions)) * 100.0)
                .round()
                / 100.0)
                .into();
        json["carbs"] = (((json["carbs"].as_f64().unwrap_or(0.0) + (i.fats * i.nbr_of_portions))
            * 100.0)
            .round()
            / 100.0)
            .into();
        json["proteins"] =
            (((json["proteins"].as_f64().unwrap_or(0.0) + (i.carbs * i.nbr_of_portions)) * 100.0)
                .round()
                / 100.0)
                .into();
        json["fats"] = (((json["proteins"].as_f64().unwrap_or(0.0)
            + (i.calories.1.replace("kcal", "").parse::<f64>().unwrap() * i.nbr_of_portions))
            * 100.0)
            .round()
            / 100.0)
            .into();
    }
    json
}
