//! Флаги стран для выпадающего списка выбора языка.
//!
//! Каждый флаг — лёгкая PNG-растровая картинка (флаги стран по ISO 3166-1,
//! растеризованные шириной 80px), встроенная в бинарник через [`include_bytes!`],
//! поэтому список языков работает полностью офлайн. Язык сопоставляется с
//! флагом страны, где он является основным (для языков нескольких стран взят
//! наиболее узнаваемый вариант: `ha`/`yo`/`ig` — Нигерия, `zu`/`af` — ЮАР и т.д.).
//! GPUI рисует [`gpui::svg`] как монохромную alpha-маску, поэтому многоцветные
//! флаги выводятся через [`gpui::img`] с заранее декодированными [`gpui::Image`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use gpui::{Image, ImageFormat};

use super::Lang;

/// Флаг страны, associated с языком, в виде PNG-байтов.
pub fn flag(lang: Lang) -> &'static [u8] {
    match lang {
        // СНГ
        Lang::Ru => include_bytes!("flags/ru.png"),
        Lang::Uk => include_bytes!("flags/ua.png"),
        Lang::Be => include_bytes!("flags/by.png"),
        Lang::Kk => include_bytes!("flags/kz.png"),
        Lang::Ky => include_bytes!("flags/kg.png"),
        Lang::Tg => include_bytes!("flags/tj.png"),
        Lang::Tk => include_bytes!("flags/tm.png"),
        Lang::Uz => include_bytes!("flags/uz.png"),
        Lang::Az => include_bytes!("flags/az.png"),
        Lang::Hy => include_bytes!("flags/am.png"),
        Lang::Ka => include_bytes!("flags/ge.png"),
        // Европа
        Lang::En => include_bytes!("flags/gb.png"),
        Lang::De => include_bytes!("flags/de.png"),
        Lang::Fr => include_bytes!("flags/fr.png"),
        Lang::Es => include_bytes!("flags/es.png"),
        Lang::Pt => include_bytes!("flags/pt.png"),
        Lang::It => include_bytes!("flags/it.png"),
        Lang::Nl => include_bytes!("flags/nl.png"),
        Lang::Pl => include_bytes!("flags/pl.png"),
        Lang::Cs => include_bytes!("flags/cz.png"),
        Lang::Sk => include_bytes!("flags/sk.png"),
        Lang::Hu => include_bytes!("flags/hu.png"),
        Lang::Ro => include_bytes!("flags/ro.png"),
        Lang::Bg => include_bytes!("flags/bg.png"),
        Lang::El => include_bytes!("flags/gr.png"),
        Lang::Sv => include_bytes!("flags/se.png"),
        Lang::No => include_bytes!("flags/no.png"),
        Lang::Da => include_bytes!("flags/dk.png"),
        Lang::Fi => include_bytes!("flags/fi.png"),
        Lang::Et => include_bytes!("flags/ee.png"),
        Lang::Lv => include_bytes!("flags/lv.png"),
        Lang::Lt => include_bytes!("flags/lt.png"),
        Lang::Hr => include_bytes!("flags/hr.png"),
        Lang::Sr => include_bytes!("flags/rs.png"),
        Lang::Sl => include_bytes!("flags/si.png"),
        Lang::Sq => include_bytes!("flags/al.png"),
        Lang::Tr => include_bytes!("flags/tr.png"),
        // Африка
        Lang::Ar => include_bytes!("flags/sa.png"),
        Lang::Sw => include_bytes!("flags/tz.png"),
        Lang::Am => include_bytes!("flags/et.png"),
        Lang::Ha => include_bytes!("flags/ng.png"),
        Lang::Yo => include_bytes!("flags/ng.png"),
        Lang::Ig => include_bytes!("flags/ng.png"),
        Lang::Zu => include_bytes!("flags/za.png"),
        Lang::Af => include_bytes!("flags/za.png"),
        Lang::So => include_bytes!("flags/so.png"),
        Lang::Mg => include_bytes!("flags/mg.png"),
        Lang::Om => include_bytes!("flags/et.png"),
        Lang::Sn => include_bytes!("flags/zw.png"),
    }
}

/// Декодированное изображение флага; кэшируется на процесс, чтобы каждый PNG
/// декодировался один раз, а не при каждом кадре рендера списка языков.
pub fn flag_image(lang: Lang) -> Arc<Image> {
    static CACHE: OnceLock<Mutex<HashMap<&'static str, Arc<Image>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(image) = cache.lock().expect("flag cache poisoned").get(lang.code()) {
        return image.clone();
    }
    let image = Arc::new(Image::from_bytes(ImageFormat::Png, flag(lang).to_vec()));
    cache
        .lock()
        .expect("flag cache poisoned")
        .insert(lang.code(), image.clone());
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ширина/высота PNG из заголовка IHDR (байты 16..24, big-endian u32).
    fn png_size(bytes: &[u8]) -> (u32, u32) {
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "не PNG-сигнатура");
        assert_eq!(&bytes[12..16], b"IHDR", "нет IHDR-чанка");
        (u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
         u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]))
    }

    #[test]
    fn every_flag_is_a_valid_png() {
        for lang in Lang::all() {
            let (w, h) = png_size(flag(*lang));
            assert!(w >= 20 && h >= 10, "{}: слишком маленький флаг {}x{}", lang.code(), w, h);
        }
    }

    #[test]
    fn flag_images_are_cached() {
        let first = flag_image(Lang::Ru);
        let second = flag_image(Lang::Ru);
        assert_eq!(Arc::as_ptr(&first), Arc::as_ptr(&second));
    }
}