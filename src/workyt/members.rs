//! Identités publiques et avatars Workyt. Aucun accès au jeton du compte.
use super::{arr, id, num, s, Value, API, SITE};
use crate::net;
use serde_json::json;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub image: String,
}

impl From<&str> for Member {
    fn from(name: &str) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }
}

pub fn valid_id(id: &str) -> bool {
    id.len() == 24 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

impl Member {
    pub fn parse(v: &Value) -> Self {
        if let Some(first) = v.as_array().and_then(|a| a.first()) {
            return Self::parse(first);
        }
        let key = v.as_str().map(String::from).unwrap_or_else(|| id(v));
        let name = s(v, "username");
        Self {
            id: if valid_id(&key) { key } else { String::new() },
            name: if name.is_empty() { s(v, "name") } else { name },
            image: s(v, "image"),
        }
    }

    pub fn label(&self) -> &str {
        if self.name.is_empty() {
            "Anonyme"
        } else {
            &self.name
        }
    }
}

pub struct Profile {
    pub user: Member,
    pub role: String,
    pub bio: String,
    pub points: u64,
    pub totals: [u64; 3],
    pub sheets: Vec<(String, String, String)>,
}

fn parse_profile(key: &str, data: &Value) -> Result<Profile, String> {
    let v = &data["user"];
    let user = Member::parse(v);
    if !valid_id(key) || user.id != key {
        return Err("Ce profil n’est pas disponible.".into());
    }
    let totals = &data["pagination"];
    Ok(Profile {
        user,
        role: s(v, "role"),
        bio: s(v, "bio"),
        points: num(v, "points"),
        totals: ["totalRevisions", "totalQuestions", "totalAnswers"].map(|k| num(totals, k)),
        sheets: arr(data, "revisions")
            .map(|r| (id(r), super::title(r), s(r, "subject")))
            .filter(|(id, t, _)| !id.is_empty() && !t.is_empty())
            .take(5)
            .collect(),
    })
}

pub fn profile(key: &str) -> Result<Profile, String> {
    if !valid_id(key) {
        return Err("Profil indisponible.".into());
    }
    let data = net::get_json(&format!("{API}/user/{key}?page=1&limit=5"))?;
    parse_profile(key, &data["data"])
}

pub struct Portrait {
    pub fallback: Option<egui::ColorImage>,
    pub photo: Option<String>,
    pub frame: Option<String>,
}

fn active(v: &Value, field: &str) -> Option<String> {
    (v["isActive"] == true)
        .then(|| s(v, field))
        .filter(|x| !x.is_empty())
}

fn portrait(ctx: &rquickjs::Ctx<'_>, key: &str, data: &Value) -> Portrait {
    let c = &data["customization"];
    let c = if c
        .get("user")
        .and_then(Value::as_str)
        .is_some_and(|id| id != key)
    {
        &Value::Null
    } else {
        c
    };
    let filename = active(&c["profileImage"], "filename").unwrap_or_default();
    let look = c["avatarLook"].to_string();
    let f = ctx.globals().get::<_, rquickjs::Function>("workytAvatar");
    let (svg, skin) = f
        .and_then(|f| f.call::<_, rquickjs::Array>((key, look, filename.as_str())))
        .and_then(|a| Ok((a.get::<String>(0)?, a.get::<bool>(1)?)))
        .unwrap_or_default();
    let fallback = crate::art::rasterize(&svg, 160);
    let photo = active(&c["customPhoto"], "url").or_else(|| {
        (!skin && !filename.is_empty()).then(|| format!("{SITE}/profile/{}", super::enc(&filename)))
    });
    let frame = active(&c["profileBorder"], "filename")
        .filter(|s| !s.starts_with("anim:"))
        .map(|s| format!("{SITE}/profile/contour/{}", super::enc(&s)));
    Portrait {
        fallback,
        photo,
        frame,
    }
}

// Un contexte local par lot, sans modules, sans réseau et sans code fourni par l’API.
fn render(keys: &[String], data: &Value) -> rquickjs::Result<Vec<(String, Portrait)>> {
    let rt = rquickjs::Runtime::new()?;
    rt.set_memory_limit(16 * 1024 * 1024);
    let ctx = rquickjs::Context::full(&rt)?;
    ctx.with(|ctx| {
        ctx.eval::<(), _>(include_str!("../../assets/avatar.js"))?;
        Ok(keys
            .iter()
            .map(|k| (k.clone(), portrait(&ctx, k, &data[k])))
            .collect())
    })
}

pub fn portraits(keys: &[String]) -> Result<Vec<(String, Portrait)>, String> {
    let v = net::send_json(
        "POST",
        &format!("{API}/users/customizations"),
        &[],
        Some(&json!({"ids":keys})),
        8,
    )?;
    render(keys, &v["data"]).map_err(|_| "Impossible de créer les avatars Workyt.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: &str = "0123456789abcdef01234567";
    const B: &str = "abcdef0123456789abcdef01";

    #[test]
    fn public_identity_is_not_the_username() {
        let u = json!({"_id":A,"username":"Camille"});
        assert_eq!(Member::parse(&json!([u])), Member::parse(&u));
        assert_eq!(
            Member::parse(&json!({"id":A,"username":"Camille"})),
            Member::parse(&u)
        );
        assert!(Member::parse(&json!("Camille")).id.is_empty());
        assert!(parse_profile(B, &json!({"user":u})).is_err());
        assert!(parse_profile(A, &json!({"user":u})).is_ok());
    }
    #[test]
    fn unique_avatar_and_equipped_look_per_id() {
        let keys = [A.to_string(), B.to_string()];
        let defaults = render(&keys, &Value::Null).unwrap();
        let pixels = |i: usize| defaults[i].1.fallback.as_ref().unwrap().pixels();
        assert_ne!(pixels(0), pixels(1));
        // Couleur de référence de Blobatar 2.7.0 dans l’application mobile.
        assert!(pixels(0).contains(&egui::Color32::from_rgb(0xd0, 0x54, 0x87)));
        let data = json!({B:{"customization":{"profileImage":{"isActive":true,"filename":"FoxyMecha.webp"}}},
        A:{"customization":{"customPhoto":{"isActive":true,"url":"/photo.webp"},"profileImage":{"isActive":true,"filename":"x.webp"},"profileBorder":{"isActive":true,"filename":"cadre.png"}}}});
        let list = render(&keys, &data).unwrap();
        assert_eq!(list[0].1.photo.as_deref(), Some("/photo.webp"));
        assert!(list[0].1.frame.as_ref().unwrap().ends_with("/cadre.png"));
        assert!(list[1].1.photo.is_none());
        assert_ne!(pixels(1), list[1].1.fallback.as_ref().unwrap().pixels());
    }
}
