//! Official weather warnings: the Met Office for the UK, INMET for Brazil. Both give one feed for the whole country, so nobody
//! learns the city: it is found here, in the names of the areas. When it is not sure that a warning is for the city, none is shown.

use super::feed::entries;
use super::net::{between, cut, get, link, norm, plain, R};
use super::places::City;
use super::Warning;
use chrono::{DateTime, Local, NaiveDateTime, Offset};

/// The worst warning for this city now. An error only when the service did not answer.
pub fn of(city: &City, now: DateTime<Local>) -> R<Option<Warning>> {
    match city.country.as_str() {
        "GB" => Ok(uk(&get("metoffice.xml", "https://www.metoffice.gov.uk/public/data/PWSCache/WarningsRSS/Region/UK", 2)?, city)),
        // INMET gives Brasília's time
        "BR" => Ok(brazil(&get("inmet.xml", "https://apiprevmet3.inmet.gov.br/avisos/rss", 8)?, city, now.with_timezone(&chrono::FixedOffset::west_opt(3 * 3600).unwrap_or(chrono::Utc.fix())).naive_local())),
        _ => Ok(None),
    }
}

/// A name as a whole word in a text: "Bath" is not in "Bathgate".
fn names(text: &str, name: &str) -> bool { !norm(name).is_empty() && format!(" {} ", words(text)).contains(&format!(" {} ", words(name))) }
fn words(s: &str) -> String { s.split(|c: char| !c.is_alphanumeric()).map(norm).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ") }

const LEVELS: [&str; 3] = ["Yellow", "Orange", "Red"];

// ---- The UK ----

/// The Met Office names counties. Big cities of these have the county's name nowhere in theirs.
const COUNTIES: &[(&str, &[&str])] = &[
    ("Greater London", &["London", "Croydon", "Bromley", "Barnet", "Ealing", "Richmond"]), ("Greater Manchester", &["Manchester", "Salford", "Bolton", "Oldham", "Stockport", "Wigan", "Rochdale", "Bury"]),
    ("West Yorkshire", &["Leeds", "Bradford", "Wakefield", "Huddersfield", "Halifax"]), ("South Yorkshire", &["Sheffield", "Doncaster", "Rotherham", "Barnsley"]),
    ("Merseyside", &["Liverpool", "Birkenhead", "St Helens", "Southport"]), ("Tyne and Wear", &["Newcastle upon Tyne", "Newcastle", "Sunderland", "Gateshead", "South Shields"]),
    ("West Midlands Conurbation", &["Birmingham", "Coventry", "Wolverhampton", "Solihull", "Dudley", "Walsall"]), ("City of Edinburgh", &["Edinburgh"]), ("Edinburgh", &["Edinburgh"]),
];

/// "Yellow warning of wind affecting South West England", with the counties and the hours in the text under it.
fn uk(xml: &str, city: &City) -> Option<Warning> {
    let mut found: Vec<(usize, Warning)> = entries(xml).iter().filter_map(|e| {
        let (title, text) = (plain(&e.title, 160), e.text(4000));
        let level = ["yellow", "amber", "red"].iter().position(|l| title.to_lowercase().starts_with(l))?;
        let all = format!("{title}, {text}");
        let mine = [&city.name, &city.area].iter().any(|n| names(&all, n.trim_start_matches("City of ")))
            || COUNTIES.iter().any(|(county, list)| list.iter().any(|c| norm(c) == norm(&city.name)) && names(&all.replace('&', " and "), county));
        if !mine { return None; }
        // "… valid from 0900 Fri 18 to 1500 Fri 18"
        let when = text.split_once(" valid from ").map(|(_, w)| w.split(". ").next().unwrap_or(w)).filter(|w| w.len() < 80).map(|w| format!(", from {}", w.trim_end_matches('.'))).unwrap_or_default();
        Some((level, Warning { line: cut(&format!("{title}{when}."), 220), url: e.link.clone(), from: "Met Office".into() }))
    }).collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().next().map(|f| f.1)
}

// ---- Brazil ----

/// INMET names IBGE's regions of each state. Those of the capitals and of some big cities; for others the city's own name must be there.
const REGIONS: &[(&str, &str)] = &[
    ("São Paulo", "Metropolitana de São Paulo"), ("Rio de Janeiro", "Metropolitana do Rio de Janeiro"), ("Belo Horizonte", "Metropolitana de Belo Horizonte"), ("Vitória", "Central Espírito-santense"),
    ("Brasília", "Distrito Federal"), ("Goiânia", "Centro Goiano"), ("Cuiabá", "Centro-Sul Mato-grossense"), ("Campo Grande", "Centro Norte de Mato Grosso do Sul"),
    ("Curitiba", "Metropolitana de Curitiba"), ("Florianópolis", "Grande Florianópolis"), ("Porto Alegre", "Metropolitana de Porto Alegre"),
    ("Salvador", "Metropolitana de Salvador"), ("Aracaju", "Leste Sergipano"), ("Maceió", "Leste Alagoano"), ("Recife", "Metropolitana de Recife"), ("João Pessoa", "Mata Paraibana"),
    ("Natal", "Leste Potiguar"), ("Fortaleza", "Metropolitana de Fortaleza"), ("Teresina", "Centro-Norte Piauiense"), ("São Luís", "Norte Maranhense"),
    ("Belém", "Metropolitana de Belém"), ("Macapá", "Sul do Amapá"), ("Manaus", "Centro Amazonense"), ("Boa Vista", "Norte de Roraima"), ("Rio Branco", "Vale do Acre"), ("Porto Velho", "Madeira-Guaporé"), ("Palmas", "Oriental do Tocantins"),
    ("Guarulhos", "Metropolitana de São Paulo"), ("Osasco", "Metropolitana de São Paulo"), ("Santo André", "Metropolitana de São Paulo"), ("Santos", "Metropolitana de São Paulo"), ("Niterói", "Metropolitana do Rio de Janeiro"), ("Petrópolis", "Metropolitana do Rio de Janeiro"),
    ("Joinville", "Norte Catarinense"), ("Blumenau", "Vale do Itajaí"), ("Balneário Camboriú", "Vale do Itajaí"), ("Itajaí", "Vale do Itajaí"), ("Londrina", "Norte Central Paranaense"), ("Maringá", "Norte Central Paranaense"), ("Foz do Iguaçu", "Oeste Paranaense"), ("Cascavel", "Oeste Paranaense"),
    ("Caxias do Sul", "Nordeste Rio-grandense"), ("Pelotas", "Sudeste Rio-grandense"), ("Uberlândia", "Triângulo Mineiro/Alto Paranaíba"), ("Juiz de Fora", "Zona da Mata"), ("Feira de Santana", "Centro Norte Baiano"), ("Campina Grande", "Agreste Paraibano"), ("Caruaru", "Agreste Pernambucano"),
];

/// INMET's names for the weather, in the page's words.
const EVENTS: &[(&str, &str)] = &[
    ("acumulado", "a lot of rain"), ("chuva", "heavy rain"), ("tempestade", "storms"), ("vendaval", "strong wind"), ("ventos costeiros", "strong wind on the coast"), ("calor", "a heat wave"),
    ("umidade", "very dry air"), ("geada", "frost"), ("frio", "cold"), ("temperatura", "much colder weather"), ("granizo", "hail"), ("neve", "snow"), ("nevoeiro", "thick fog"), ("mar", "a rough sea"),
];

/// "2026-12-22 10:00:00.0" or "22/12/2026 10:00", after a word such as "Início".
fn when(text: &str, word: &str) -> Option<NaiveDateTime> {
    let at: String = text.split_once(word)?.1.trim_start_matches([':', ' ']).chars().take(16).collect();
    NaiveDateTime::parse_from_str(&at, "%Y-%m-%d %H:%M").or_else(|_| NaiveDateTime::parse_from_str(&at, "%d/%m/%Y %H:%M")).ok()
}

fn brazil(xml: &str, city: &City, now: NaiveDateTime) -> Option<Warning> {
    let region = REGIONS.iter().find(|(c, _)| norm(c) == norm(&city.name)).map(|r| r.1);
    let mut found: Vec<(usize, Warning)> = entries(xml).iter().filter_map(|e| {
        let text = e.text(12_000);
        let title = e.title.to_lowercase();
        let level = if title.contains("grande perigo") { 2 } else if title.contains("potencial") { 0 } else if title.contains("perigo") { 1 } else { return None };
        // the areas stand after "Aviso para as Áreas:"; the text before them can name a city for another reason
        let areas = text.split_once("Áreas:").or_else(|| text.split_once("Área"))?.1;
        let areas = areas.split("Link").next().unwrap_or(areas);
        let mine = match region { Some(r) => areas.split(',').any(|a| words(a) == words(r)), None => areas.split(',').any(|a| words(a) == words(&city.name)) };
        let (from, to) = (when(&text, "Início"), when(&text, "Fim"));
        if !mine || to.is_some_and(|t| t < now) || from.is_some_and(|f| f > now + chrono::TimeDelta::hours(24)) { return None; }
        let event = between(&format!("{title}."), "aviso de ", ".").to_string();
        let what = EVENTS.iter().find(|(p, _)| event.contains(p)).map_or(event.clone(), |e| e.1.to_string());
        if what.is_empty() { return None; }
        let until = to.map(|t| format!(", until {}", if t.date() == now.date() { t.format("%H:%M").to_string() } else { t.format("%A %H:%M").to_string() })).unwrap_or_default();
        let starts = from.filter(|f| *f > now).map(|f| format!(", from {}", if f.date() == now.date() { f.format("%H:%M").to_string() } else { f.format("%A %H:%M").to_string() })).unwrap_or_default();
        let own = text.split_once("Link Gráfico").and_then(|(_, r)| r.split_whitespace().next()).unwrap_or_default();
        Some((level, Warning { line: cut(&format!("{} warning: {what} in {}{starts}{until}.", LEVELS[level], city.name), 220), url: link(own).unwrap_or_else(|| e.link.clone()), from: "INMET".into() }))
    }).collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().next().map(|f| f.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::places::tests::city;

    fn at(s: &str) -> NaiveDateTime { NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap() }

    #[test]
    fn a_warning_in_the_uk_is_found_by_the_county() {
        let xml = include_str!("samples/metoffice.xml");
        let w = |c: City| uk(xml, &c);
        let b = w(City { area: "City of Bristol".into(), ..city("Bristol", "", "GB") }).unwrap();
        assert_eq!((b.line.as_str(), b.from.as_str()), ("Amber warning of wind affecting South West England, from 0900 Tue 22 to 1500 Tue 22.", "Met Office"), "the worse of two");
        assert!(b.url.starts_with("https://www.metoffice.gov.uk/"));
        assert!(w(city("Leeds", "", "GB")).unwrap().line.starts_with("Yellow warning of snow, ice affecting Yorkshire"), "West Yorkshire");
        assert_eq!(w(City { area: "Norfolk".into(), ..city("Norwich", "", "GB") }), None);
        assert_eq!(w(city("Bath", "", "GB")), None, "Bathgate is another town");
    }

    #[test]
    fn a_warning_in_brazil_is_found_by_the_region() {
        let xml = include_str!("samples/inmet.xml");
        let w = |name: &str, now: &str| brazil(xml, &city(name, "", "BR"), at(now));
        let s = w("São Paulo", "2026-12-22 09:00").unwrap();
        assert_eq!((s.line.as_str(), s.from.as_str(), s.url.as_str()), ("Orange warning: storms in São Paulo, from 10:00, until Wednesday 10:00.", "INMET", "https://avisos.inmet.gov.br/52002"));
        assert_eq!(w("São Paulo", "2026-12-23 08:00").unwrap().line, "Orange warning: storms in São Paulo, until 10:00.");
        assert_eq!(w("São Paulo", "2026-12-24 08:00"), None, "it is over");
        assert_eq!(w("Goiânia", "2026-12-22 09:00").unwrap().line, "Yellow warning: heavy rain in Goiânia, until 23:59.");
        for no in ["Manaus", "Campinas", "Recife"] { assert_eq!(w(no, "2026-12-22 09:00"), None, "{no}"); }
    }

    #[test]
    fn a_broken_feed_gives_no_warning() {
        for bad in ["", "<html>busy</html>", "<rss><channel><title>Met Office warnings for UK</title></channel></rss>", "<item><title>Perigo</title><link>https://a.example/</link></item>", "<item><title>Red</title><link>https://a.example/</link><description>ç</description></item>"] {
            assert_eq!(uk(bad, &city("London", "", "GB")), None);
            assert_eq!(brazil(bad, &city("São Paulo", "", "BR"), at("2026-12-22 09:00")), None);
        }
        assert_eq!((when("Início: 22/12/2026 10:00", "Início"), when("Fim ção", "Fim"), when("", "Fim")), (Some(at("2026-12-22 10:00")), None, None));
    }
}
