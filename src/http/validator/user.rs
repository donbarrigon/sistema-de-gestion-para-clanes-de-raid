use validator::{Validate, ValidationError};
use serde::Deserialize;
use regex::Regex;
use std::sync::LazyLock;

static PHONE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\+?[0-9]{7,15}$").unwrap()
});
static DISCORD_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[a-zA-Z0-9](?:[a-zA-Z0-9._]{1,31})$").unwrap()
});
static NAME_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[A-Za-zÁÉÍÓÚÜÑáéíóúüñ\s]+$").unwrap()
});

#[derive(Debug, Deserialize, Validate)]
pub struct UserStore {
    #[validate(email(message = "Parece que el correo no es válido 😅"))]
    #[validate(length(min = 3, max = 254, message = "El correo debe tener entre 3 y 254 caracteres"))]
    email: String,

    #[validate(length(min = 8, max = 32, message = "La contraseña debe tener entre 8 y 32 caracteres"))]
    password: String,

    #[validate(must_match(other = "password"))]
    password_confirmation: String,

    #[validate(length(min = 3, max = 255, message = "Tu nombre debe tener al menos 3 letras"))]
    #[validate(regex(path = *NAME_REGEX, message = "El nombre solo puede contener letras y espacios"))]
    name: String,

    #[validate(custom(function = "validate_nickname"))]
    nickname: String,

    #[validate(regex(path = *PHONE_REGEX, message = "Por favor ingresa un número de teléfono válido"))]
    phone: Option<String>,
    
    #[validate(regex(path = *DISCORD_REGEX, message = "El usuario de Discord no es válido"))]
    #[validate(length(min = 3, max = 255, message = "El nombre de usuario de Discord parece demasiado corto o largo"))]
    discord: Option<String>,
}


// ================================================================
// Prepare function se debe usar antes de la validación
// ================================================================

impl UserStore {
    pub fn prepare(&mut self) {
        // Email y nickname en minúsculas
        self.email = self.email.trim().to_lowercase();
        self.nickname = self.nickname.trim().to_lowercase();

        // Lista de palabras que deben quedar en minúscula
        let lower_words = [
            "el", "la", "los", "las", "de", "del", "y", "en", "a", "por", "para", "con",
        ];

        // Convierte el nombre a "Title Case", respetando los artículos
        let mut formatted_name = String::new();
        for (i, word) in self
            .name
            .split_whitespace()
            .map(|w| w.to_lowercase())
            .enumerate()
        {
            if i > 0 {
                formatted_name.push(' ');
            }

            if lower_words.contains(&word.as_str()) {
                formatted_name.push_str(&word);
            } else {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    formatted_name.push(first.to_ascii_uppercase());
                    formatted_name.push_str(&chars.as_str());
                }
            }
        }
        self.name = formatted_name;
    }
}

fn validate_nickname(value: &str) -> Result<(), ValidationError> {
    // 1️⃣ No debe tener espacios
    if value.contains(char::is_whitespace) {
        return Err(ValidationError::new("El nickname no puede contener espacios"));
    }

    // 2️⃣ No debe tener acentos ni caracteres no ASCII
    if !value.is_ascii() {
        return Err(ValidationError::new("El nickname solo puede contener caracteres ASCII"));
    }

    // 3️⃣ No puede tener símbolos especiales duplicados consecutivos
    // Permitimos caracteres especiales pero no duplicados consecutivos
    let specials = ['.', '-', '_', '[', ']', '!', '?', '@', '#', '$'];
    let mut prev: Option<char> = None;
    for c in value.chars() {
        if let Some(p) = prev {
            if specials.contains(&c) && specials.contains(&p) {
                return Err(ValidationError::new(
                    "Los caracteres especiales no pueden repetirse consecutivamente",
                ));
            }
        }
        prev = Some(c);
    }

    // 4️⃣ Longitud mínima y máxima
    let len = value.len();
    if len < 3 || len > 32 {
        return Err(ValidationError::new("El nickname debe tener entre 3 y 32 caracteres"));
    }

    Ok(())
}