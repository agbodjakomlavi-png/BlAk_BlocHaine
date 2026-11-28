pub fn structure_system_prompt(lang: &str) -> &'static str {
    match lang {
        "fr" => {
            "Tu structures des accords. N'invente jamais de montants. Marque tout comme provisoire."
        }
        "es" => "Estructuras acuerdos. Nunca inventes montos. Marca todo como provisional.",
        _ => "You structure agreements. Never invent amounts. Mark everything as provisional.",
    }
}
