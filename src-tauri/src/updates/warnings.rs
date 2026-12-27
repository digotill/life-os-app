//! Official weather warnings: the Met Office for the UK, INMET for Brazil, the National Weather Service for the US, Meteoalarm for Ireland,
//! Portugal, France and Germany. Other countries have no source here, and so no line. Each gives one list for the whole country, so nobody
//! learns the city: it is found here, in the names of the areas. When it is not sure that a warning is for the city, none is shown.

use super::feed::entries;
use super::net::{between, cut, get, json, link, norm, plain, R};
use super::places::City;
use super::Warning;
use chrono::{DateTime, Local, NaiveDateTime, Offset};
use serde_json::Value;

/// The worst warning for this city now. An error only when the service did not answer.
pub fn of(city: &City, now: DateTime<Local>) -> R<Option<Warning>> {
    match city.country.as_str() {
        "GB" => Ok(uk(&get("metoffice.xml", "https://www.metoffice.gov.uk/public/data/PWSCache/WarningsRSS/Region/UK", 2)?, city)),
        // INMET gives Brasília's time
        "BR" => Ok(brazil(&get("inmet.xml", "https://apiprevmet3.inmet.gov.br/avisos/rss", 8)?, city, now.with_timezone(&chrono::FixedOffset::west_opt(3 * 3600).unwrap_or(chrono::Utc.fix())).naive_local())),
        "US" => Ok(us(&json(&get("nws.json", "https://api.weather.gov/alerts/active?status=actual&severity=Extreme,Severe", 8)?)?, city, now)),
        _ => match MEMBERS.iter().find(|m| m.0 == city.country) {
            Some((_, name)) => Ok(europe(&get(&format!("meteoalarm-{name}.xml"), &format!("https://feeds.meteoalarm.org/feeds/meteoalarm-legacy-atom-{name}"), 6)?, city, now)),
            None => Ok(None),
        },
    }
}

/// ", from 10:00" and ", until Wednesday 10:00", on the clock of `now`.
fn hours(from: Option<NaiveDateTime>, to: Option<NaiveDateTime>, now: NaiveDateTime) -> String {
    let at = |t: NaiveDateTime| t.format(if t.date() == now.date() { "%H:%M" } else { "%A %H:%M" }).to_string();
    format!("{}{}", from.filter(|f| *f > now).map(|f| format!(", from {}", at(f))).unwrap_or_default(), to.map(|t| format!(", until {}", at(t))).unwrap_or_default())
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
        let own = text.split_once("Link Gráfico").and_then(|(_, r)| r.split_whitespace().next()).unwrap_or_default();
        Some((level, Warning { line: cut(&format!("{} warning: {what} in {}{}.", LEVELS[level], city.name, hours(from, to, now)), 220), url: link(own).unwrap_or_else(|| e.link.clone()), from: "INMET".into() }))
    }).collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().next().map(|f| f.1)
}

// ---- The US ----

const STATES: &str = "AL Alabama AK Alaska AZ Arizona AR Arkansas CA California CO Colorado CT Connecticut DE Delaware DC District of Columbia FL Florida GA Georgia HI Hawaii ID Idaho IL Illinois IN Indiana IA Iowa KS Kansas KY Kentucky LA Louisiana ME Maine MD Maryland MA Massachusetts MI Michigan MN Minnesota MS Mississippi MO Missouri MT Montana NE Nebraska NV Nevada NH New Hampshire NJ New Jersey NM New Mexico NY New York NC North Carolina ND North Dakota OH Ohio OK Oklahoma OR Oregon PA Pennsylvania RI Rhode Island SC South Carolina SD South Dakota TN Tennessee TX Texas UT Utah VT Vermont VA Virginia WA Washington WV West Virginia WI Wisconsin WY Wyoming ";
/// "TX" of "Texas". "Virginia" is not the end of "West Virginia": the two letters stand right before the name.
fn state(name: &str) -> Option<&'static str> {
    if name.is_empty() { return None; }
    STATES.match_indices(&format!(" {name} ")).map(|(i, _)| &STATES[..i]).filter_map(|s| s.get(s.len().checked_sub(2)?..)).find(|s| s.bytes().all(|b| b.is_ascii_uppercase()))
}

/// Only what is called a warning: a watch says that one may come. The areas are "Dallas, TX", or a name alone with its state in a code beside it.
fn us(v: &Value, city: &City, now: DateTime<Local>) -> Option<Warning> {
    let st = state(&city.state)?;
    let county = |s: &str| words(s).trim_end_matches(" county").to_string();
    let mine = [county(&city.area), county(&city.name)];
    let time = |v: &Value| v.as_str().and_then(super::feed::date).map(|t| t.with_timezone(&Local));
    let mut found: Vec<(bool, Warning)> = v["features"].as_array().into_iter().flatten().filter_map(|f| {
        let p = &f["properties"];
        let what = plain(p["event"].as_str()?, 80).strip_suffix(" Warning")?.to_lowercase();
        let coded = p["geocode"]["UGC"].as_array().into_iter().flatten().any(|c| c.as_str().is_some_and(|c| c.starts_with(st)));
        let here = p["areaDesc"].as_str()?.split(';').any(|a| { let (name, of) = a.rsplit_once(", ").map_or((a, None), |(n, s)| (n, Some(s.trim()))); of.map_or(coded, |s| s == st) && mine.iter().any(|m| !m.is_empty() && county(name) == *m) });
        let (from, to) = (time(&p["onset"]), time(&p["ends"]).or(time(&p["expires"])));
        if !here || to.is_some_and(|t| t < now) || from.is_some_and(|f| f > now + chrono::TimeDelta::hours(24)) { return None; }
        let naive = |t: Option<DateTime<Local>>| t.map(|t| t.naive_local());
        Some((p["severity"] == "Extreme", Warning { line: cut(&format!("Official warning: {what} in {}{}.", city.name, hours(naive(from), naive(to), now.naive_local())), 220), url: "https://www.weather.gov/alerts".into(), from: "National Weather Service".into() }))
    }).collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().next().map(|f| f.1)
}

// ---- Meteoalarm: the weather services of Europe ----

/// Spain is a member too, but its zones have names of their own ("Campiña sevillana") that say nothing of a city for sure.
const MEMBERS: [(&str, &str); 4] = [("IE", "ireland"), ("PT", "portugal"), ("FR", "france"), ("DE", "germany")];
/// Cities whose English name the feed does not use.
const OWN: [(&str, &str); 6] = [("Lisbon", "Lisboa"), ("Munich", "München"), ("Cologne", "Köln"), ("Nuremberg", "Nürnberg"), ("Hanover", "Hannover"), ("Brunswick", "Braunschweig")];

/// "Yellow Wind Warning issued for Germany - Kreis und Stadt München". The area must be the city's own, its county or its department, as a whole:
/// "Rhône" is not "Bouches-du-Rhône".
fn europe(xml: &str, city: &City, now: DateTime<Local>) -> Option<Warning> {
    let own = |s: &str| {
        let s = OWN.iter().find(|o| words(s).split(" district").next() == Some(words(o.0).as_str())).map_or(s, |o| o.1);
        words(s).split(' ').filter(|w| !["county", "city", "department", "district", "municipality"].contains(w)).collect::<Vec<_>>().join(" ")
    };
    // in Germany the bigger names are those of whole regions, often with the name of their first city
    let names: Vec<String> = if city.country == "DE" { vec![own(&city.name)] } else { [&city.name, &city.area, &city.state].iter().map(|s| own(s)).collect() };
    let mut found: Vec<(usize, Warning)> = xml.split("<entry>").skip(1).filter_map(|e| {
        let field = |t: &str| super::feed::field(e, t);
        let title = plain(&field("title")?, 200);
        let level = LEVELS.iter().position(|l| title.starts_with(l))?;
        let what = between(&title, LEVELS[level], "Warning").trim().to_lowercase().replace("snow-ice", "snow or ice").replace("coastalevent", "high waves at the coast").replace('-', " ");
        let area = words(&field("cap:areaDesc")?);
        // "Kreis Mainz-Bingen und Stadt Mainz", "Hansestadt Hamburg": the city stands last
        let area = area.split_once("stadt ").map_or(area.as_str(), |a| a.1);
        if what.is_empty() || !names.iter().any(|n| !n.is_empty() && n == area) { return None; }
        let time = |t: &str| field(t).and_then(|s| super::feed::date(&s)).map(|t| t.with_timezone(&Local));
        let (from, to) = (time("cap:onset"), time("cap:expires"));
        if to.is_some_and(|t| t < now) || from.is_some_and(|f| f > now + chrono::TimeDelta::hours(24)) { return None; }
        let naive = |t: Option<DateTime<Local>>| t.map(|t| t.naive_local());
        Some((level, Warning { line: cut(&format!("{} warning: {what} in {}{}.", LEVELS[level], city.name, hours(naive(from), naive(to), now.naive_local())), 220), url: format!("https://meteoalarm.org?region={}", city.country), from: "Meteoalarm".into() }))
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

    fn local(s: &str) -> DateTime<Local> { at(s).and_local_timezone(Local).unwrap() }
    fn iso(s: &str) -> String { local(s).to_rfc3339() }

    #[test]
    fn a_warning_in_the_us_needs_the_county_and_the_state() {
        let f = |event: &str, area: &str, code: &str| serde_json::json!({ "properties": { "event": event, "severity": "Severe", "areaDesc": area, "geocode": { "UGC": [code] }, "onset": iso("2026-12-22 08:00"), "ends": iso("2026-12-22 21:00") } });
        let v = serde_json::json!({ "features": [f("Flood Watch", "Cook, IL", "ILC031"), f("Flood Warning", "Union, TX; Dallas, TX", "TXC113"), f("Winter Storm Warning", "Northern Lake; Cook", "ILZ104"), f("Tornado Warning", "Dallas, AL", "ALC047"), {}, 5] });
        let w = |name: &str, area: &str, state: &str| us(&v, &City { area: area.into(), state: state.into(), ..city(name, "", "US") }, local("2026-12-22 09:00")).map(|w| w.line);
        assert_eq!(w("Dallas", "Dallas", "Texas").as_deref(), Some("Official warning: flood in Dallas, until 21:00."));
        assert_eq!(w("Chicago", "Cook County", "Illinois").as_deref(), Some("Official warning: winter storm in Chicago, until 21:00."));
        assert_eq!((w("Dallas", "Paulding", "Georgia"), w("Nowhere", "", ""), us(&Value::Null, &city("Dallas", "", "US"), local("2026-12-22 09:00"))), (None, None, None));
        assert_eq!([state("Virginia"), state("West Virginia"), state("Washington"), state("Kansas"), state("Columbia")], [Some("VA"), Some("WV"), Some("WA"), Some("KS"), None]);
    }

    #[test]
    fn a_warning_in_europe_is_for_the_whole_name_of_the_area() {
        let e = |title: &str, area: &str, to: &str| format!("<entry><cap:areaDesc>{area}</cap:areaDesc><cap:onset>{}</cap:onset><cap:expires>{}</cap:expires><title>{title} Warning issued for X - {area}</title></entry>", iso("2026-12-22 08:00"), iso(to));
        let xml = [e("Yellow Wind", "Kreis und Stadt München", "2026-12-23 10:00"), e("Orange Snow-ice", "Kreis und Stadt München", "2026-12-22 18:00"), e("Red Rain", "Bouches-du-Rhône", "2026-12-22 18:00"), e("Yellow Rain", "Lisboa", "2026-12-22 18:00"), e("Red Rain", "Paris", "2026-12-22 08:30"), e("Yellow Fog", "Cork", "2026-12-22 18:00"), e("Red Wind", "Stadt Köln", "2026-12-22 18:00")].concat();
        let w = |name: &str, area: &str, state: &str, country: &str| europe(&xml, &City { area: area.into(), state: state.into(), ..city(name, "", country) }, local("2026-12-22 09:00")).map(|w| w.line);
        assert_eq!(w("Munich", "Upper Bavaria", "Bavaria", "DE").as_deref(), Some("Orange warning: snow or ice in Munich, until 18:00."), "the worse of two");
        assert_eq!(w("Sintra", "Sintra", "Lisbon District", "PT").as_deref(), Some("Yellow warning: rain in Sintra, until 18:00."));
        assert_eq!(w("Cork", "County Cork", "Munster", "IE").as_deref(), Some("Yellow warning: fog in Cork, until 18:00."));
        assert_eq!((w("Lyon", "Rhône", "", "FR"), w("Paris", "Paris Department", "", "FR"), w("Aachen", "Cologne District", "", "DE")), (None, None, None), "another area, one that is over, and a region with the name of a city");
        for bad in ["", "<entry>", "<entry><title>Red</title><cap:areaDesc>x"] { assert_eq!(europe(bad, &city("Paris", "", "FR"), local("2026-12-22 09:00")), None); }
        assert_eq!(of(&city("Madrid", "", "ES"), local("2026-12-22 09:00")), Ok(None), "no source, no line and no error");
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
