//! The countries whose home news the page can show: one to six, chosen in the window Topics (`news_countries`), Brazil and the UK until then.
//! Brazil's public agency may be read by Claude (world.rs). Every other newsroom is links in its own order: its words go to the page and
//! never to Claude, so a headline stands in the language of its country. The page has the same names (`src/lib/updates/countries.ts`, a test holds them together).

use serde_json::Value;
use std::collections::BTreeSet;

/// One newsroom of a country. `paths`: a page of another part of it is left out, as sport and the world stand in other places.
pub struct Room { pub file: &'static str, pub name: &'static str, pub url: &'static str, pub hosts: &'static [&'static str], pub paths: &'static [&'static str] }

pub struct Country {
    /// two small letters, as in the settings
    pub id: &'static str,
    /// its part of the edition; the first two are older than the choice and have a name of their own
    pub part: &'static str,
    /// its name on the page, and what "Less of this" hides
    pub name: &'static str,
    /// its name in a sentence
    pub said: &'static str,
    pub europe: bool,
    /// Words that name it in a story of the world.
    pub words: &'static [&'static str],
    /// None: Agência Brasil, in world.rs
    pub room: Option<Room>,
    /// Its headlines are in English. Else `big` and `small` are all the words there are to choose by.
    pub english: bool,
    /// What touches life there: whole words or two together in English, parts of words in another language.
    pub big: &'static [&'static str],
    /// Sport, stars, deaths and a single crime.
    pub small: &'static [&'static str],
}

pub static ALL: [Country; 11] = [
    Country { id: "gb", part: "uk", name: "UK", said: "the United Kingdom", europe: true, english: true, words: &["united kingdom", "britain", "british", "england", "scotland", "wales", "london"],
        room: Some(Room { file: "bbc-uk.xml", name: "BBC News", url: "https://feeds.bbci.co.uk/news/uk/rss.xml", hosts: &["bbc.co.uk", "bbc.com"], paths: &["/news/"] }), big: &[], small: &[] },
    Country { id: "br", part: "brazil", name: "Brazil", said: "Brazil", europe: false, english: false, words: &["brazil", "brazilian", "brasil", "são paulo", "sao paulo", "rio de janeiro", "brasília"], room: None, big: &[], small: &[] },
    Country { id: "us", part: "us", name: "US", said: "the United States", europe: false, english: true, words: &["united states", "american", "washington", "white house", "new york", "california", "texas", "florida"],
        room: Some(Room { file: "home-us.xml", name: "PBS News", url: "https://www.pbs.org/newshour/feeds/rss/headlines", hosts: &["pbs.org"], paths: &["/newshour/nation/", "/newshour/politics/", "/newshour/economy/", "/newshour/health/", "/newshour/education/"] }),
        big: &["congress", "senate", "supreme court", "white house", "medicare", "medicaid", "social security", "shutdown", "tariffs", "federal reserve", "minimum wage", "health care", "hurricane", "tornado", "tornadoes", "wildfire", "wildfires", "student loans"], small: &[] },
    Country { id: "ca", part: "ca", name: "Canada", said: "Canada", europe: false, english: true, words: &["canada", "canadian", "ottawa", "toronto", "quebec", "ontario", "alberta", "british columbia"],
        room: Some(Room { file: "home-ca.xml", name: "CBC News", url: "https://www.cbc.ca/webfeed/rss/rss-canada", hosts: &["cbc.ca"], paths: &["/news/canada/", "/news/politics/", "/news/business/", "/news/health/"] }),
        big: &["ottawa", "supreme court", "health care", "tariffs", "wildfire", "wildfires", "canada post", "bank of canada", "power outage", "power outages", "without power"], small: &[] },
    Country { id: "ie", part: "ie", name: "Ireland", said: "Ireland", europe: true, english: true, words: &["ireland", "irish", "dublin"],
        room: Some(Room { file: "home-ie.xml", name: "RTÉ News", url: "https://www.rte.ie/feeds/rss/?index=/news/ireland/", hosts: &["rte.ie"], paths: &["/news/ireland/", "/news/politics/", "/news/business/", "/news/health/", "/news/education/", "/news/regional/"] }),
        big: &["dáil", "taoiseach", "tánaiste", "hse", "referendum", "met éireann", "eirgrid"], small: &[] },
    Country { id: "au", part: "au", name: "Australia", said: "Australia", europe: false, english: true, words: &["australia", "australian", "sydney", "melbourne", "canberra", "queensland", "victoria", "new south wales"],
        room: Some(Room { file: "home-au.xml", name: "The Guardian", url: "https://www.theguardian.com/australia-news/rss", hosts: &["theguardian.com"], paths: &["/australia-news/"] }),
        big: &["medicare", "ndis", "rba", "high court", "centrelink", "bushfire", "bushfires", "cyclone", "cost of living", "superannuation"], small: &[] },
    Country { id: "pt", part: "pt", name: "Portugal", said: "Portugal", europe: true, english: false, words: &["portugal", "portuguese", "lisbon"],
        room: Some(Room { file: "home-pt.xml", name: "RTP", url: "https://www.rtp.pt/noticias/rss/politica", hosts: &["rtp.pt"], paths: &["/noticias/politica/", "/noticias/economia/", "/noticias/pais/"] }),
        big: &["governo", "ministr", "parlament", "eleiç", "orçamento", "impost", "inflaç", "preço", "salári", "pensões", "emprego", "saúde", "hospita", "urgência", "médic", "vacina", "greve", "comboio", "aeroport", "habitaç", "rendas", "escola", "professor", "universidade", "imigra", "incêndio", "tempestade", "protecção civil", "proteção civil", "lei"],
        small: &["futebol", "mort", "morre", "homicíd", "ferid", "assassin", "acidente", "colisão", "detid", "julgamento", "tribunal", "cadáver", "desaparecid"] },
    Country { id: "es", part: "es", name: "Spain", said: "Spain", europe: true, english: false, words: &["spain", "spanish", "madrid", "barcelona", "catalonia"],
        room: Some(Room { file: "home-es.xml", name: "El País", url: "https://feeds.elpais.com/mrss-s/pages/ep/site/elpais.com/section/espana/portada", hosts: &["elpais.com"], paths: &["/espana/"] }),
        big: &["gobierno", "ministr", "congreso", "senado", "eleccion", "electoral", "presupuesto", "impuesto", "inflación", "precio", "salari", "pensiones", "empleo", "sanidad", "hospital", "médic", "vacuna", "huelga", "trenes", "aeropuerto", "vivienda", "alquiler", "escuela", "universidad", "inmigra", "migrator", "incendio", "temporal", "investidura", "constitución", "ley"],
        small: &["fútbol", "muert", "muere", "asesin", "homicid", "herid", "accidente", "detenid", "juicio", "cadáver", "desaparecid", "en imágenes"] },
    Country { id: "fr", part: "fr", name: "France", said: "France", europe: true, english: false, words: &["france", "french", "paris"],
        room: Some(Room { file: "home-fr.xml", name: "franceinfo", url: "https://www.franceinfo.fr/titres.rss", hosts: &["franceinfo.fr"], paths: &["/politique/", "/economie/", "/societe/", "/sante/", "/environnement/", "/elections/", "/meteo/"] }),
        big: &["gouvernement", "ministre", "assemblée", "sénat", "élection", "électoral", "présidentielle", "budget", "impôt", "inflation", "prix", "salaire", "retraite", "emploi", "chômage", "santé", "hôpita", "médecin", "vaccin", "grippe", "grève", "sncf", "trains", "aéroport", "logement", "loyer", "école", "professeur", "université", "immigration", "incendie", "tempête", "canicule", "météo", "électricité", "loi"],
        small: &["football", "mort", "morts", "meurt", "meurtre", "tué", "assassin", "blessé", "accident", "procès", "écroué", "interpell", "cadavre", "disparition", "disparu", "rappeur"] },
    Country { id: "de", part: "de", name: "Germany", said: "Germany", europe: true, english: false, words: &["germany", "german", "berlin", "munich"],
        room: Some(Room { file: "home-de.xml", name: "tagesschau", url: "https://www.tagesschau.de/inland/index~rss2.xml", hosts: &["tagesschau.de"], paths: &["/inland/"] }),
        big: &["regierung", "minister", "bundestag", "bundesrat", "koalition", "bundestagswahl", "landtagswahl", "neuwahl", "wahlen", "haushalt", "steuer", "inflation", "preise", "mindestlohn", "rente", "arbeitsmarkt", "gesundheit", "krankenkasse", "krankenhaus", "versicher", "pflege", "impfung", "impfstoff", "grippe", "streik", "bahn", "flughaf", "wohnung", "miete", "schule", "lehrer", "energie", "strompreis", "migration", "asyl", "bürgergeld", "hochwasser", "sturm", "unwetter", "gesetz"],
        small: &["fußball", "bundesliga", "tote", "toter", "getötet", "gestorben", "mord", "verletzt", "leiche", "unfall", "prozess", "anklage", "vermisst", "attentat", "anschlag"] },
    Country { id: "in", part: "in", name: "India", said: "India", europe: false, english: true, words: &["india", "indian", "delhi", "mumbai", "new delhi"],
        room: Some(Room { file: "home-in.xml", name: "The Hindu", url: "https://www.thehindu.com/news/national/feeder/default.rss", hosts: &["thehindu.com"], paths: &["/news/national/"] }),
        big: &["supreme court", "lok sabha", "rajya sabha", "gst", "rbi", "aadhaar", "monsoon", "cyclone", "railways", "high court"], small: &[] },
];

/// Until the choice is made: the two that were there before it, in the order of the page.
const FIRST: [&str; 2] = ["br", "gb"];
const MOST: usize = 6;

pub fn of(id: &str) -> Option<&'static Country> { ALL.iter().find(|c| c.id == id) }
pub fn part(part: &str) -> Option<&'static Country> { ALL.iter().find(|c| c.part == part) }

/// Whether this may be the setting `news_countries`: one to six of them, each once.
pub fn valid(v: &Value) -> bool {
    v.as_array().is_some_and(|l| { let mut had = BTreeSet::new(); (1..=MOST).contains(&l.len()) && l.iter().all(|c| c.as_str().is_some_and(|c| of(c).is_some() && had.insert(c))) })
}

/// The chosen ones, in the order of the page.
pub fn chosen(setting: &Value) -> Vec<&'static Country> {
    let ids: Vec<&str> = if valid(setting) { setting.as_array().into_iter().flatten().filter_map(Value::as_str).collect() } else { FIRST.to_vec() };
    ids.into_iter().filter_map(of).collect()
}

/// The country a shop is asked for its prices in, by the two big letters of where he is: "GB" is "gb", and so is one that is not on the list.
pub fn shop(country: &str) -> &'static str { ALL.iter().find(|c| c.id.eq_ignore_ascii_case(country)).map_or("gb", |c| c.id) }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_choice_is_one_to_six_and_the_old_two_without_it() {
        let ids = |v: Value| chosen(&v).iter().map(|c| c.part).collect::<Vec<_>>();
        assert_eq!(ids(Value::Null), ["brazil", "uk"]);
        assert_eq!(ids(json!(["us", "gb"])), ["us", "uk"]);
        assert_eq!(ids(json!(["gone"])), ["brazil", "uk"], "a setting that is broken by hand");
        for bad in [json!([]), json!(["gb", "gb"]), json!(["gb", "br", "us", "fr", "ca", "ie", "au"]), json!("gb"), json!(["GB"]), json!([1])] { assert!(!valid(&bad), "{bad}"); }
        assert_eq!((shop("BR"), shop("US"), shop("JP"), shop("")), ("br", "us", "gb", "gb"));
    }

    #[test]
    fn each_country_stands_once_and_no_part_has_the_name_of_a_topic() {
        for c in &ALL {
            assert_eq!(ALL.iter().filter(|x| x.id == c.id || x.part == c.part).count(), 1, "{}", c.id);
            assert!(super::super::topics::topic(c.part).is_none() && !["one", "world", "ai", "out", "good", "picture"].contains(&c.part));
            assert!(c.room.is_none() == (c.id == "br") && (c.english || c.room.is_none() || (!c.big.is_empty() && !c.small.is_empty())), "{}", c.id);
        }
    }
}
