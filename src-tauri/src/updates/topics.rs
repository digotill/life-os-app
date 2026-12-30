//! The topics the user follows: Anime, Games, Football and so on. Each one that is on has its own part of the page, a few stories at most.
//! First comes what is big: something is out, got its date, won a big prize or set a record, and either a list that people keep says so
//! (Wikipedia, AniList, TVmaze) or two newsrooms tell the same thing. The rest of its room has the newest headlines of its newsrooms, so a topic
//! that is on is never empty while one of them answers. Nothing comes twice: `repeats` knows what any part of the page said in the last two
//! weeks, in any newsroom's words. A topic that is off is not in `TOPICS` for this file:
//! `wanted` leaves it out before the first request.
//! Newsrooms are read as links, like the BBC: their words go to the page and never to Claude. Only what `open` says may go there.

use super::editor::Before;
use super::feed::{entries, Entry};
use super::net::{self, bare, cut, get, json, plain, with, R};
use super::world::{bbc, Raw};
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, TimeDelta};
use serde_json::{json as obj, Value};
use std::collections::{BTreeMap, BTreeSet};

pub struct Topic {
    /// its name in the setting and in the edition; the page has its words
    pub id: &'static str,
    feeds: &'static [&'static Feed],
    /// Words that tell the topic in a feed for more than one, and in Wikipedia's lists.
    words: &'static [&'static str],
    /// What counts as big here: a football club releases a shirt every week.
    takes: &'static [Kind],
    /// Its photos in photos.txt, for a story whose source has none; "" when there are none.
    pub photos: &'static str,
}

/// One newsroom. `whole`: all of its feed is about the topic. `open`: its words may be read by Claude, as those of NASA, which are nobody's.
struct Feed { file: &'static str, name: &'static str, url: &'static str, whole: bool, open: bool }
const fn feed(file: &'static str, name: &'static str, url: &'static str, whole: bool) -> Feed { Feed { file, name, url, whole, open: false } }

static ANN: Feed = feed("t-ann.xml", "Anime News Network", "https://www.animenewsnetwork.com/news/rss.xml?ann-edition=us", true);
static MAL: Feed = feed("t-mal.xml", "MyAnimeList", "https://myanimelist.net/rss/news.xml", true);
static CRUNCHYROLL: Feed = feed("t-crunchyroll.xml", "Crunchyroll News", "https://cr-news-api-service.prd.crunchyrollsvc.com/v1/en-US/rss", true);
static CORNER: Feed = feed("t-anime-corner.xml", "Anime Corner", "https://animecorner.me/feed/", true);
static GEMATSU: Feed = feed("t-gematsu.xml", "Gematsu", "https://www.gematsu.com/feed", true);
static EUROGAMER: Feed = feed("t-eurogamer.xml", "Eurogamer", "https://www.eurogamer.net/feed/news", true);
static PLAYSTATION: Feed = feed("t-playstation.xml", "PlayStation Blog", "https://blog.playstation.com/feed/", true);
static XBOX: Feed = feed("t-xbox.xml", "Xbox Wire", "https://news.xbox.com/en-us/feed/", true);
static GUARDIAN_FILM: Feed = feed("t-guardian-film.xml", "The Guardian", "https://www.theguardian.com/film/rss", true);
static GUARDIAN_MUSIC: Feed = feed("t-guardian-music.xml", "The Guardian", "https://www.theguardian.com/music/rss", true);
static VARIETY: Feed = feed("t-variety.xml", "Variety", "https://variety.com/feed/", false);
static DEADLINE: Feed = feed("t-deadline.xml", "Deadline", "https://deadline.com/feed/", false);
static BBC_ARTS: Feed = feed("t-bbc-arts.xml", "BBC News", "https://feeds.bbci.co.uk/news/entertainment_and_arts/rss.xml", false);
static NME: Feed = feed("t-nme.xml", "NME", "https://www.nme.com/news/music/feed", true);
static BILLBOARD: Feed = feed("t-billboard.xml", "Billboard", "https://www.billboard.com/feed/", true);
static ARS: Feed = feed("t-ars.xml", "Ars Technica", "https://feeds.arstechnica.com/arstechnica/index", false);
static VERGE: Feed = feed("t-verge.xml", "The Verge", "https://www.theverge.com/rss/index.xml", false);
static BBC_TECH: Feed = feed("t-bbc-tech.xml", "BBC News", "https://feeds.bbci.co.uk/news/technology/rss.xml", false);
static BBC_SCIENCE: Feed = feed("t-bbc-science.xml", "BBC News", "https://feeds.bbci.co.uk/news/science_and_environment/rss.xml", false);
static GUARDIAN_SCIENCE: Feed = feed("t-guardian-science.xml", "The Guardian", "https://www.theguardian.com/science/rss", true);
static SCIENCE_IN: Feed = feed("t-science.xml", "ScienceDaily", "https://www.sciencedaily.com/rss/top/science.xml", true);
static SCIENCE2_IN: Feed = feed("t-science2.xml", "ScienceAlert", "https://www.sciencealert.com/feed", true);
static SCIENCE3_IN: Feed = feed("t-science3.xml", "New Scientist", "https://www.newscientist.com/feed/home/", true);
static NASA: Feed = Feed { open: true, ..feed("t-nasa.xml", "NASA", "https://www.nasa.gov/news-release/feed/", true) };
static SPACE: Feed = feed("t-space.xml", "Space.com", "https://www.space.com/feeds/all", true);
static SPACENEWS: Feed = feed("t-spacenews.xml", "SpaceNews", "https://spacenews.com/feed/", true);
static BBC_FOOTBALL: Feed = feed("t-bbc-football.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/football/rss.xml", true);
static GUARDIAN_FOOTBALL: Feed = feed("t-guardian-football.xml", "The Guardian", "https://www.theguardian.com/football/rss", true);
static BBC_F1: Feed = feed("t-bbc-f1.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/formula1/rss.xml", true);
static AUTOSPORT: Feed = feed("t-autosport.xml", "Autosport", "https://www.autosport.com/rss/f1/news/", true);
static GUARDIAN_F1: Feed = feed("t-guardian-f1.xml", "The Guardian", "https://www.theguardian.com/sport/formulaone/rss", true);
static GUARDIAN_BOOKS: Feed = feed("t-guardian-books.xml", "The Guardian", "https://www.theguardian.com/books/rss", true);
static LITHUB: Feed = feed("t-lithub.xml", "Literary Hub", "https://lithub.com/feed/", true);
static GSMARENA: Feed = feed("t-gsmarena.xml", "GSMArena", "https://www.gsmarena.com/rss-news-reviews.php3", true);
static TOMS: Feed = feed("t-toms.xml", "Tom's Hardware", "https://www.tomshardware.com/feeds/all", true);
// the topics of 21, two or three newsrooms for each
static POLITICS_IN: Feed = feed("t-politics.xml", "BBC News", "https://feeds.bbci.co.uk/news/politics/rss.xml", true);
static POLITICS2_IN: Feed = feed("t-politics2.xml", "The Guardian", "https://www.theguardian.com/politics/rss", true);
static LONDON_IN: Feed = feed("t-london.xml", "BBC News", "https://feeds.bbci.co.uk/news/england/london/rss.xml", true);
static LONDON2_IN: Feed = feed("t-london2.xml", "The Guardian", "https://www.theguardian.com/uk/london/rss", true);
static LONDON3_IN: Feed = feed("t-london3.xml", "Londonist", "https://londonist.com/feed", true);
static BUSINESS_IN: Feed = feed("t-business.xml", "BBC News", "https://feeds.bbci.co.uk/news/business/rss.xml", true);
static BUSINESS2_IN: Feed = feed("t-business2.xml", "The Guardian", "https://www.theguardian.com/uk/business/rss", true);
static STUDENTS_IN: Feed = feed("t-students.xml", "BBC News", "https://feeds.bbci.co.uk/news/education/rss.xml", true);
static STUDENTS2_IN: Feed = feed("t-students2.xml", "The Guardian", "https://www.theguardian.com/education/rss", true);
static HAPPY_IN: Feed = feed("t-happy.xml", "Good News Network", "https://www.goodnewsnetwork.org/feed/", true);
static CLIMATE_IN: Feed = feed("t-climate.xml", "The Guardian", "https://www.theguardian.com/environment/rss", true);
static CLIMATE2_IN: Feed = feed("t-climate2.xml", "Carbon Brief", "https://www.carbonbrief.org/feed/", true);
static CODE_IN: Feed = feed("t-code.xml", "Hacker News", "https://hnrss.org/newest?points=200", true);
static CODE2_IN: Feed = feed("t-code2.xml", "Lobsters", "https://lobste.rs/rss", true);
static CODE3_IN: Feed = feed("t-code3.xml", "InfoQ", "https://www.infoq.com/feed/", true);
static WINDOWS_IN: Feed = feed("t-windows.xml", "Windows Central", "https://www.windowscentral.com/feeds.xml", true);
static WINDOWS2_IN: Feed = feed("t-windows2.xml", "Windows Latest", "https://www.windowslatest.com/feed/", true);
static ROBOTS_IN: Feed = feed("t-robots.xml", "IEEE Spectrum", "https://spectrum.ieee.org/feeds/topic/robotics.rss", true);
static ROBOTS2_IN: Feed = feed("t-robots2.xml", "Tech Xplore", "https://techxplore.com/rss-feed/robotics-news/", true);
static SECURITY_IN: Feed = feed("t-security.xml", "BleepingComputer", "https://www.bleepingcomputer.com/feed/", true);
static SECURITY2_IN: Feed = feed("t-security2.xml", "The Hacker News", "https://feeds.feedburner.com/TheHackersNews", true);
static SECURITY3_IN: Feed = feed("t-security3.xml", "Krebs on Security", "https://krebsonsecurity.com/feed/", true);
static STARTUPS_IN: Feed = feed("t-startups.xml", "TechCrunch", "https://techcrunch.com/feed/", true);
static STARTUPS2_IN: Feed = feed("t-startups2.xml", "Sifted", "https://sifted.eu/feed", true);
static CRYPTO_IN: Feed = feed("t-crypto.xml", "CoinDesk", "https://www.coindesk.com/arc/outboundfeeds/rss/", true);
static CRYPTO2_IN: Feed = feed("t-crypto2.xml", "Cointelegraph", "https://cointelegraph.com/rss", true);
static THREED_IN: Feed = feed("t-threed.xml", "80 Level", "https://80.lv/feed/", true);
static THREED2_IN: Feed = feed("t-threed2.xml", "CG Channel", "https://www.cgchannel.com/feed/", true);
static THREED3_IN: Feed = feed("t-threed3.xml", "BlenderNation", "https://www.blendernation.com/feed/", true);
static CREATORS_IN: Feed = feed("t-creators.xml", "Tubefilter", "https://www.tubefilter.com/feed/", true);
static CREATORS2_IN: Feed = feed("t-creators2.xml", "Dexerto", "https://www.dexerto.com/youtube/feed/", true);
static HEALTH_IN: Feed = feed("t-health.xml", "BBC News", "https://feeds.bbci.co.uk/news/health/rss.xml", true);
static HEALTH2_IN: Feed = feed("t-health2.xml", "The Guardian", "https://www.theguardian.com/society/health/rss", true);
static FITNESS_IN: Feed = feed("t-fitness.xml", "Fitness Volt", "https://fitnessvolt.com/feed/", true);
static FITNESS2_IN: Feed = feed("t-fitness2.xml", "Muscle & Fitness", "https://www.muscleandfitness.com/feed/", true);
static FITNESS3_IN: Feed = feed("t-fitness3.xml", "The Guardian", "https://www.theguardian.com/lifeandstyle/fitness/rss", true);
static MIND_IN: Feed = feed("t-mind.xml", "PsyPost", "https://www.psypost.org/feed/", true);
static MIND2_IN: Feed = feed("t-mind2.xml", "ScienceDaily", "https://www.sciencedaily.com/rss/mind_brain.xml", true);
static NATURE_IN: Feed = feed("t-nature.xml", "The Guardian", "https://www.theguardian.com/environment/wildlife/rss", true);
static NATURE2_IN: Feed = feed("t-nature2.xml", "Mongabay", "https://news.mongabay.com/feed/", true);
static HISTORY_IN: Feed = feed("t-history.xml", "Archaeology Magazine", "https://archaeologymag.com/feed/", true);
static HISTORY2_IN: Feed = feed("t-history2.xml", "Smithsonian", "https://www.smithsonianmag.com/rss/history/", true);
static HISTORY3_IN: Feed = feed("t-history3.xml", "Phys.org", "https://phys.org/rss-feed/science-news/archaeology-fossils/", true);
static ART_IN: Feed = feed("t-art.xml", "The Guardian", "https://www.theguardian.com/artanddesign/rss", true);
static ART2_IN: Feed = feed("t-art2.xml", "Colossal", "https://www.thisiscolossal.com/feed/", true);
static ART3_IN: Feed = feed("t-art3.xml", "Dezeen", "https://www.dezeen.com/feed/", true);
static PHOTO_IN: Feed = feed("t-photo.xml", "PetaPixel", "https://petapixel.com/feed/", true);
static THEATRE_IN: Feed = feed("t-theatre.xml", "The Guardian", "https://www.theguardian.com/stage/rss", true);
static COMICS_IN: Feed = feed("t-comics.xml", "Comics Beat", "https://www.comicsbeat.com/feed/", true);
static COMICS2_IN: Feed = feed("t-comics2.xml", "CBR", "https://www.cbr.com/feed/category/comics/", true);
static KPOP_IN: Feed = feed("t-kpop.xml", "Soompi", "https://www.soompi.com/category/music/feed", true);
static FASHION_IN: Feed = feed("t-fashion.xml", "The Guardian", "https://www.theguardian.com/fashion/rss", true);
static FASHION2_IN: Feed = feed("t-fashion2.xml", "Highsnobiety", "https://www.highsnobiety.com/feeds/rss", true);
static FOOD_IN: Feed = feed("t-food.xml", "The Guardian", "https://www.theguardian.com/food/rss", true);
static FOOD2_IN: Feed = feed("t-food2.xml", "Eater", "https://www.eater.com/rss/index.xml", true);
static TRAVEL_IN: Feed = feed("t-travel.xml", "The Guardian", "https://www.theguardian.com/uk/travel/rss", true);
static CARS_IN: Feed = feed("t-cars.xml", "Autocar", "https://www.autocar.co.uk/rss", true);
static CARS2_IN: Feed = feed("t-cars2.xml", "Motor1", "https://www.motor1.com/rss/news/all/", true);
static CARS3_IN: Feed = feed("t-cars3.xml", "Electrek", "https://electrek.co/feed/", true);
static PLANES_IN: Feed = feed("t-planes.xml", "Simple Flying", "https://simpleflying.com/feed/", true);
static PLANES2_IN: Feed = feed("t-planes2.xml", "FlightGlobal", "https://www.flightglobal.com/rss", true);
static LEGO_IN: Feed = feed("t-lego.xml", "Brick Fanatics", "https://www.brickfanatics.com/feed/", true);
static LEGO2_IN: Feed = feed("t-lego2.xml", "Brickset", "https://brickset.com/feed", true);
static ESPORTS_IN: Feed = feed("t-esports.xml", "Dexerto", "https://www.dexerto.com/esports/feed/", true);
static ESPORTS2_IN: Feed = feed("t-esports2.xml", "Esports Insider", "https://esportsinsider.com/feed", true);
static ESPORTS3_IN: Feed = feed("t-esports3.xml", "HLTV", "https://www.hltv.org/rss/news", true);
static BASKETBALL_IN: Feed = feed("t-basketball.xml", "ESPN", "https://www.espn.com/espn/rss/nba/news", true);
static BASKETBALL2_IN: Feed = feed("t-basketball2.xml", "The Guardian", "https://www.theguardian.com/sport/nba/rss", true);
static BASKETBALL3_IN: Feed = feed("t-basketball3.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/basketball/rss.xml", true);
static TENNIS_IN: Feed = feed("t-tennis.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/tennis/rss.xml", true);
static TENNIS2_IN: Feed = feed("t-tennis2.xml", "The Guardian", "https://www.theguardian.com/sport/tennis/rss", true);
static FIGHTING_IN: Feed = feed("t-fighting.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/boxing/rss.xml", true);
static FIGHTING2_IN: Feed = feed("t-fighting2.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/mixed-martial-arts/rss.xml", true);
static FIGHTING3_IN: Feed = feed("t-fighting3.xml", "MMA Fighting", "https://www.mmafighting.com/rss/current.xml", true);
static FIGHTING4_IN: Feed = feed("t-fighting4.xml", "The Guardian", "https://www.theguardian.com/sport/boxing/rss", true);
static CRICKET_IN: Feed = feed("t-cricket.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/cricket/rss.xml", true);
static CRICKET2_IN: Feed = feed("t-cricket2.xml", "The Guardian", "https://www.theguardian.com/sport/cricket/rss", true);
static RUGBY_IN: Feed = feed("t-rugby.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/rugby-union/rss.xml", true);
static RUGBY2_IN: Feed = feed("t-rugby2.xml", "The Guardian", "https://www.theguardian.com/sport/rugby-union/rss", true);
static CYCLING_IN: Feed = feed("t-cycling.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/cycling/rss.xml", true);
static CYCLING2_IN: Feed = feed("t-cycling2.xml", "The Guardian", "https://www.theguardian.com/sport/cycling/rss", true);
static ATHLETICS_IN: Feed = feed("t-athletics.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/athletics/rss.xml", true);
static ATHLETICS2_IN: Feed = feed("t-athletics2.xml", "The Guardian", "https://www.theguardian.com/sport/athletics/rss", true);
static GOLF_IN: Feed = feed("t-golf.xml", "BBC Sport", "https://feeds.bbci.co.uk/sport/golf/rss.xml", true);
static GOLF2_IN: Feed = feed("t-golf2.xml", "The Guardian", "https://www.theguardian.com/sport/golf/rss", true);
static CHESS_IN: Feed = feed("t-chess.xml", "Lichess", "https://lichess.org/feed.atom", true);
static CHESS2_IN: Feed = feed("t-chess2.xml", "ChessBase", "https://en.chessbase.com/feed", true);

/// Every topic of its own, in the order of the card. The words of the page are in `src/lib/updates/topics.ts`, a test holds the two together.
pub static TOPICS: [Topic; 52] = {
    use Kind::*;
    const ALL: &[Kind] = &[Out, Date, Prize, Record];
    [
        // its own questions to GitHub: github.rs
        Topic { id: "github", feeds: &[], words: &[], takes: ALL, photos: "github" },
        Topic { id: "anime", feeds: &[&ANN, &MAL, &CRUNCHYROLL, &CORNER], words: &["anime", "manga"], takes: ALL, photos: "anime" },
        Topic { id: "games", feeds: &[&GEMATSU, &EUROGAMER, &PLAYSTATION, &XBOX], words: &["video game", "video games", "game awards", "nintendo", "playstation", "xbox"], takes: ALL, photos: "games" },
        Topic { id: "films", feeds: &[&VARIETY, &DEADLINE, &BBC_ARTS, &GUARDIAN_FILM], words: &["film", "films", "movie", "movies", "series", "season", "box office", "oscar", "oscars", "academy award", "academy awards", "emmy", "emmys", "bafta", "golden globe", "golden globes", "palme d or", "netflix", "disney", "hbo", "pixar", "actor", "actress", "director"], takes: ALL, photos: "films" },
        Topic { id: "music", feeds: &[&NME, &BILLBOARD, &BBC_ARTS, &GUARDIAN_MUSIC], words: &["music", "album", "albums", "song", "songs", "single", "singer", "band", "tour", "concert", "grammy", "grammys", "brit awards", "eurovision", "spotify", "chart"], takes: ALL, photos: "music" },
        Topic { id: "tech", feeds: &[&ARS, &VERGE, &BBC_TECH], words: &["apple", "google", "microsoft", "amazon", "meta", "samsung", "sony", "tesla", "intel", "nvidia", "amd", "chip", "chips", "software", "windows", "browser", "robot", "robots", "headset", "smart", "app", "internet", "computer", "battery", "startup"], takes: ALL, photos: "tech" },
        Topic { id: "science", feeds: &[&SCIENCE2_IN, &SCIENCE3_IN, &SCIENCE_IN, &BBC_SCIENCE, &GUARDIAN_SCIENCE], words: &["science", "scientists", "scientist", "researchers", "physics", "chemistry", "medicine", "biology", "fossil", "fossils", "dinosaur", "vaccine", "species", "dna", "nobel", "archaeologists", "telescope", "malaria", "cancer", "nature", "hottest", "warmest"], takes: &[Out, Prize, Record], photos: "science" },
        Topic { id: "space", feeds: &[&NASA, &SPACE, &SPACENEWS], words: &["nasa", "esa", "spacex", "spacecraft", "rocket", "moon", "mars", "orbit", "astronaut", "astronauts", "asteroid", "comet", "space station", "lunar", "satellite", "spaceflight"], takes: ALL, photos: "space" },
        Topic { id: "football", feeds: &[&BBC_FOOTBALL, &GUARDIAN_FOOTBALL], words: &["football", "fifa", "uefa", "premier league", "champions league", "fa cup", "la liga", "serie a", "ballon d or", "world cup", "copa america", "libertadores", "brasileirão"], takes: &[Prize, Record], photos: "football" },
        Topic { id: "f1", feeds: &[&BBC_F1, &AUTOSPORT, &GUARDIAN_F1], words: &["formula one", "formula 1", "f1", "grand prix"], takes: ALL, photos: "f1" },
        Topic { id: "books", feeds: &[&GUARDIAN_BOOKS, &LITHUB, &BBC_ARTS], words: &["book", "books", "novel", "novels", "author", "writer", "booker", "pulitzer", "literature", "poet", "poetry"], takes: ALL, photos: "books" },
        Topic { id: "phones", feeds: &[&GSMARENA, &TOMS, &VERGE, &ARS], words: &["phone", "phones", "iphone", "ipad", "galaxy", "pixel", "android", "ios", "laptop", "laptops", "macbook", "tablet", "gpu", "cpu", "ryzen", "radeon", "geforce", "rtx", "snaperagon", "monitor", "processor", "steam deck"], takes: ALL, photos: "phones" },
        Topic { id: "politics", feeds: &[&POLITICS_IN, &POLITICS2_IN], words: &[], takes: ALL, photos: "Politics" },
        Topic { id: "london", feeds: &[&LONDON_IN, &LONDON2_IN, &LONDON3_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "business", feeds: &[&BUSINESS_IN, &BUSINESS2_IN], words: &[], takes: ALL, photos: "Money" },
        Topic { id: "students", feeds: &[&STUDENTS_IN, &STUDENTS2_IN], words: &[], takes: ALL, photos: "Society" },
        Topic { id: "happy", feeds: &[&HAPPY_IN], words: &[], takes: ALL, photos: "Nature" },
        Topic { id: "climate", feeds: &[&CLIMATE_IN, &CLIMATE2_IN], words: &[], takes: ALL, photos: "Nature" },
        Topic { id: "code", feeds: &[&CODE_IN, &CODE2_IN, &CODE3_IN], words: &[], takes: ALL, photos: "tech" },
        Topic { id: "windows", feeds: &[&WINDOWS_IN, &WINDOWS2_IN], words: &[], takes: ALL, photos: "phones" },
        Topic { id: "robots", feeds: &[&ROBOTS_IN, &ROBOTS2_IN], words: &[], takes: ALL, photos: "tech" },
        Topic { id: "security", feeds: &[&SECURITY_IN, &SECURITY2_IN, &SECURITY3_IN], words: &[], takes: ALL, photos: "tech" },
        Topic { id: "startups", feeds: &[&STARTUPS_IN, &STARTUPS2_IN], words: &[], takes: ALL, photos: "Money" },
        Topic { id: "crypto", feeds: &[&CRYPTO_IN, &CRYPTO2_IN], words: &[], takes: ALL, photos: "Money" },
        Topic { id: "threed", feeds: &[&THREED_IN, &THREED2_IN, &THREED3_IN], words: &[], takes: ALL, photos: "tech" },
        Topic { id: "creators", feeds: &[&CREATORS_IN, &CREATORS2_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "health", feeds: &[&HEALTH_IN, &HEALTH2_IN], words: &[], takes: ALL, photos: "Health" },
        Topic { id: "fitness", feeds: &[&FITNESS_IN, &FITNESS2_IN, &FITNESS3_IN], words: &[], takes: ALL, photos: "Health" },
        Topic { id: "mind", feeds: &[&MIND_IN, &MIND2_IN], words: &[], takes: ALL, photos: "Science" },
        Topic { id: "nature", feeds: &[&NATURE_IN, &NATURE2_IN], words: &[], takes: ALL, photos: "Nature" },
        Topic { id: "history", feeds: &[&HISTORY_IN, &HISTORY2_IN, &HISTORY3_IN], words: &[], takes: ALL, photos: "Culture" },
        Topic { id: "art", feeds: &[&ART_IN, &ART2_IN, &ART3_IN], words: &[], takes: ALL, photos: "Culture" },
        Topic { id: "photo", feeds: &[&PHOTO_IN], words: &[], takes: ALL, photos: "Culture" },
        Topic { id: "theatre", feeds: &[&THEATRE_IN], words: &[], takes: ALL, photos: "Culture" },
        Topic { id: "comics", feeds: &[&COMICS_IN, &COMICS2_IN], words: &[], takes: ALL, photos: "books" },
        Topic { id: "kpop", feeds: &[&KPOP_IN], words: &[], takes: ALL, photos: "music" },
        Topic { id: "fashion", feeds: &[&FASHION_IN, &FASHION2_IN], words: &[], takes: ALL, photos: "Culture" },
        Topic { id: "food", feeds: &[&FOOD_IN, &FOOD2_IN], words: &[], takes: ALL, photos: "Culture" },
        Topic { id: "travel", feeds: &[&TRAVEL_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "cars", feeds: &[&CARS_IN, &CARS2_IN, &CARS3_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "planes", feeds: &[&PLANES_IN, &PLANES2_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "lego", feeds: &[&LEGO_IN, &LEGO2_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "esports", feeds: &[&ESPORTS_IN, &ESPORTS2_IN, &ESPORTS3_IN], words: &[], takes: ALL, photos: "games" },
        Topic { id: "basketball", feeds: &[&BASKETBALL_IN, &BASKETBALL2_IN, &BASKETBALL3_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "tennis", feeds: &[&TENNIS_IN, &TENNIS2_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "fighting", feeds: &[&FIGHTING_IN, &FIGHTING2_IN, &FIGHTING3_IN, &FIGHTING4_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "cricket", feeds: &[&CRICKET_IN, &CRICKET2_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "rugby", feeds: &[&RUGBY_IN, &RUGBY2_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "cycling", feeds: &[&CYCLING_IN, &CYCLING2_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "athletics", feeds: &[&ATHLETICS_IN, &ATHLETICS2_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "golf", feeds: &[&GOLF_IN, &GOLF2_IN], words: &[], takes: ALL, photos: "" },
        Topic { id: "chess", feeds: &[&CHESS_IN, &CHESS2_IN], words: &[], takes: ALL, photos: "" },
    ]
};
pub fn topic(id: &str) -> Option<&'static Topic> { TOPICS.iter().find(|t| t.id == id) }

// ---- The choice of the user ----

/// The parts of the page that he can turn on and off, besides the topics. "news" is the big story, the world and the chosen countries.
const PARTS: [&str; 5] = ["news", "ai", "out", "good", "picture"];
/// On until he chooses: all there was, and the two he named.
const FIRST: [&str; 8] = ["news", "ai", "github", "out", "anime", "games", "good", "picture"];

/// Whether this may be the setting `updates_topics`: names of parts, in their order, each once.
pub fn valid(v: &Value) -> bool {
    v.as_array().is_some_and(|l| { let mut had = BTreeSet::new(); l.iter().all(|t| t.as_str().is_some_and(|t| (PARTS.contains(&t) || topic(t).is_some()) && had.insert(t))) })
}

/// The parts to make, by their names in the edition; `home` are those of the countries. What is off is not here, so nothing of it is asked for.
pub fn wanted(setting: &Value, home: &[&'static str]) -> Vec<String> {
    let on: Vec<&str> = match setting.as_array() { Some(l) => l.iter().filter_map(Value::as_str).collect(), None => FIRST.to_vec() };
    let mut out: Vec<String> = vec![];
    for t in on {
        if ["out", "good", "picture"].contains(&t) { continue; } // parts of an older page: the choice stays saved, nothing is made
        let parts = if t == "news" { [&["one", "world"], home].concat() } else { vec![t] };
        for p in parts { if (PARTS.contains(&t) || topic(t).is_some()) && !out.iter().any(|o| o == p) { out.push(p.to_string()); } }
    }
    out
}

// ---- What is big ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { /** it is there today */ Out, /** its day is known now */ Date, Prize, Record, /** a headline of the last days, for the room that is left */ News }

/// Small letters and one space between words, with one at each end, so whole words are found: " the oscars ".
fn small(s: &str) -> String { format!(" {} ", s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")) }
fn has(said: &str, words: &[&str]) -> bool { words.iter().any(|w| said.contains(&format!(" {w} "))) }

/// What makes a headline big, or None. By words, as no newsroom marks it. Talk about a thing is no news of it: a review, a list, a rumour, a question.
pub fn big(title: &str, day: NaiveDate) -> Option<Kind> {
    const TALK: [&str; 35] = ["review", "reviews", "how to", "everything we know", "what we know", "everything you need", "deal", "deals", "discount", "rumour", "rumours", "rumor", "rumors", "leak", "leaks", "leaked", "opinion", "interview", "podcast", "quiz", "preview", "reportedly", "could", "might", "ranked", "explained", "recap", "hands on", "obituary", "dies", "nominations", "nominated", "odds", "shortlist", "longlist"];
    const STARTS: [&str; 24] = ["best", "top", "how", "why", "what", "when", "where", "which", "who", "is", "are", "can", "should", "will", "watch", "listen", "opinion", "live", "every", "inside", "meet", "from", "after", "if"];
    const PRIZE: [&str; 34] = ["award", "awards", "prize", "oscar", "oscars", "grammy", "grammys", "nobel", "booker", "pulitzer", "bafta", "baftas", "emmy", "emmys", "ballon d or", "golden globe", "golden globes", "palme d or", "golden lion", "eurovision", "cup", "title", "championship", "championships", "champions league", "premier league", "trophy", "medal", "game of the year", "album of the year", "grand prix", "final", "world champion", "world champions"];
    const WON: [&str; 17] = ["wins", "won", "awarded", "crowned", "becomes", "become", "clinches", "clinch", "seals", "secures", "lifts", "lift", "takes home", "goes to", "beats", "beat", "defeats"];
    const BREAKS: [&str; 28] = ["break", "breaks", "broke", "breaking", "broken", "sets", "set", "smashes", "hits", "new", "high", "highest", "lowest", "fastest", "longest", "most", "biggest", "largest", "sells", "sales", "world", "all time", "box office", "attendance", "hottest", "warmest", "earns", "ever"];
    const COMES: [&str; 35] = ["launch", "launches", "launching", "launched", "premiered", "release", "releases", "releasing", "released", "premiere", "premieres", "premiering", "debut", "debuts", "arrive", "arrives", "arriving", "open", "opens", "begins", "starts", "returns", "return", "coming", "comes", "hits", "lands", "streams", "slated", "scheduled", "due", "out", "announced", "delayed", "opening"];
    const OUT: [&str; 27] = ["out now", "now available", "available now", "now out", "is out", "are out", "out today", "released", "releases", "launches", "launched", "arrives", "premieres", "premiered", "debuts", "debuted", "unveils", "unveiled", "introduces", "goes on sale", "starts today", "lands", "landed", "discover", "discovers", "discovered", "lifts off"];
    /// What comes out all the time around a thing, and is not the thing.
    const PART: [&str; 19] = ["statement", "trailer", "teaser", "update", "patch", "screenshots", "demo", "report", "clip", "footage", "poster", "visual", "beta", "video", "photos", "results", "schedule", "lineup", "discount"];

    let t = small(title);
    let first = t.split_whitespace().next()?;
    let second = t.split_whitespace().nth(1).unwrap_or_default();
    // "10 games to play": a list. "2026 Booker Prize" and "10 million copies" are none
    let list = first.len() < 4 && first.bytes().all(|b| b.is_ascii_digit()) && !["million", "billion", "years"].contains(&second);
    if title.trim_end().ends_with('?') || STARTS.contains(&first) || list || has(&t, &TALK) { return None; }
    // "beat Exampton to win the cup" is a win, "want to win the cup" is a wish
    let hopes = (t.contains(" to win ") && !has(&t, &["beat", "beats", "defeat", "defeats"])) || has(&t, &["can win", "must win", "hopes", "bid", "wants", "draw"]);
    if !hopes && has(&t, &PRIZE) && (has(&t, &WON) || t.contains(" win ")) { return Some(Kind::Prize); }
    let many = has(&t, &["million copies", "million sold", "million players", "billion"]) && has(&t, &["passes", "crosses", "tops", "hits", "reaches", "sells", "sold", "surpasses", "earns"]);
    if many || (t.contains(" record ") && !has(&t, &["record label", "record deal", "record store", "record company"]) && has(&t, &BREAKS)) { return Some(Kind::Record); }
    let when = when(title, day);
    if has(&t, &COMES) {
        match when {
            Some(When::On(d)) if d > day => return Some(Kind::Date),
            Some(When::On(d)) if day - d <= TimeDelta::days(2) => return if has(&t, &PART) { None } else { Some(Kind::Out) },
            Some(When::Later) => return Some(Kind::Date),
            Some(When::On(_)) => return None, // it speaks of an old day
            None => {}
        }
    }
    if has(&t, &["release date", "launch date", "premiere date", "opening date"]) { return Some(Kind::Date); }
    (has(&t, &OUT) && !has(&t, &PART)).then_some(Kind::Out)
}

const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
fn month(w: &str) -> Option<u32> { let w = w.to_lowercase(); MONTHS.iter().position(|m| *m == w || (w.len() == 3 && m.starts_with(&w)) || (w == "sept" && *m == "september")).map(|i| i as u32 + 1) }

#[derive(Debug, PartialEq)]
enum When { On(NaiveDate), /** a month, a season or a year to come */ Later }

/// The day a headline names: "March 5", "5 March 2027", "in March", "spring 2027". Without a year it is the nearest such day.
fn when(title: &str, day: NaiveDate) -> Option<When> {
    let w: Vec<&str> = title.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let number = |i: Option<usize>| i.and_then(|i| w.get(i)).and_then(|x| x.trim_end_matches(|c: char| c.is_alphabetic()).parse::<u32>().ok());
    let year = |i: usize| number(Some(i)).filter(|y| (2000..=2100).contains(y)).map(|y| y as i32);
    for (i, x) in w.iter().enumerate() {
        let Some(m) = month(x) else { continue };
        let one = |n: Option<u32>| n.filter(|d| (1..=31).contains(d));
        let (d, y) = match (one(number(Some(i + 1))), one(number(i.checked_sub(1)))) { (Some(d), _) => (Some(d), year(i + 2)), (None, Some(d)) => (Some(d), year(i + 1)), _ => (None, year(i + 1)) };
        // "may" is a word too: only with a number beside it
        if m == 5 && d.is_none() && y.is_none() { continue; }
        let y0 = y.unwrap_or(day.year());
        let Some(d) = d else {
            // a month alone: this one is as good as now, one that is over belongs to the next year
            return Some(if y.is_some_and(|y| (y, m) < (day.year(), day.month())) { When::On(NaiveDate::from_ymd_opt(y0, m, 1)?) } else { When::Later });
        };
        let at = NaiveDate::from_ymd_opt(y0, m, d)?;
        // "January 9" in December is the one to come, "December 24" in January the one that was
        let near = if y.is_some() { at } else if day - at > TimeDelta::days(183) { NaiveDate::from_ymd_opt(y0 + 1, m, d)? } else if at - day > TimeDelta::days(183) { NaiveDate::from_ymd_opt(y0 - 1, m, d)? } else { at };
        return Some(When::On(near));
    }
    let t = small(title);
    if has(&t, &["today", "tonight"]) { return Some(When::On(day)); }
    let next = day.year() + 1;
    if has(&t, &["next year", "next month", "next week", "tomorrow", &next.to_string(), &(next + 1).to_string()]) { return Some(When::Later); }
    has(&t, &["this spring", "this summer", "this autumn", "this fall", "this winter", "next spring", "next summer", "next autumn", "next fall"]).then_some(When::Later)
}

// ---- Nothing twice ----

/// The names in a headline, without the words that every newsroom chooses for itself, and the number of a second or third part.
fn names(title: &str) -> (BTreeSet<String>, BTreeSet<u32>) {
    const DROP: &str = " the and for with from into over under after before of in on at to by as an is are was be its it his her their this that these than then about out up off new now today tonight tomorrow yesterday next this first more \
launch launches launched launching release releases released releasing premiere premieres premiered premiering debut debuts debuted arrive arrives arrived arriving open opens begin begins start starts started return returns coming comes come hits hit lands landed available streams streaming slated scheduled set sets due gets get got reveals revealed reveal announces announced announce confirms confirmed unveils unveiled introduces brings heads date dates day window delayed delay goes sale \
wins win won award awards awarded prize takes take home crowned becomes become clinches clinch seals secures beats beat defeats final title best record records breaks break broke broken breaking smashes passes crosses tops reaches sells sold million billion copies players fastest highest biggest most ever \
anime manga game games video film films movie movies tv show series season part cour volume album single song book novel phone smartphone official officially globally global worldwide world exclusive edition full ps4 ps5 xbox pc switch steam crunchyroll netflix disney prime hbo max has have had will says said ";
    const UNITS: &str = " million billion years year goals goal days day hours months weeks percent points point times copies games players people episodes gb tb inch year-old ";
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    // "3-1" is a score: its two numbers are no part of a series
    let text: String = title.split_whitespace().filter(|w| !w.trim_matches(|c: char| !c.is_alphanumeric()).split_once(['-', '–']).is_some_and(|(a, b)| digits(a) && digits(b))).flat_map(|w| [w, " "]).collect();
    let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let at = |i: usize| words.get(i).copied().unwrap_or_default().to_lowercase();
    let (mut out, mut numbers) = (BTreeSet::new(), BTreeSet::new());
    for (i, raw) in words.iter().enumerate() {
        let w = &at(i);
        if let Some(n) = part_number(w, raw.chars().all(|c| "IVX".contains(c))) {
            let by_month = month(&at(i + 1)).is_some() || (i > 0 && month(&at(i - 1)).is_some());
            if i > 0 && n > 0 && n < 100 && !by_month && !UNITS.contains(&format!(" {} ", at(i + 1))) { numbers.insert(n); }
            continue;
        }
        if w.chars().count() < 2 || DROP.contains(&format!(" {w} ")) || month(w).is_some() && w != "may" && w != "march" { continue; }
        // "scientists" and "scientist" are one
        out.insert(w.strip_suffix('s').filter(|s| s.len() > 3 && !s.ends_with('s')).unwrap_or(w).to_string());
    }
    (out, numbers)
}
/// "2", "2nd", "second" and "II" are one number.
fn part_number(w: &str, roman: bool) -> Option<u32> {
    if let Ok(n) = w.trim_end_matches(|c: char| c.is_alphabetic()).parse::<u32>() && ["", "st", "nd", "rd", "th"].contains(&w.trim_start_matches(|c: char| c.is_ascii_digit())) { return Some(n); }
    if roman && w.len() > 1 { return ["ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii", "xiii", "xiv", "xv", "xvi"].iter().position(|r| *r == w).map(|i| i as u32 + 2); }
    ["second", "third", "fourth", "fifth", "sixth"].iter().position(|r| *r == w).map(|i| i as u32 + 2)
}

/// Whether two headlines tell of the same thing, each in its own words: most of the names of the shorter one stand in the other.
/// "Lantern Quest 2" and "Lantern Quest 3" are two things.
pub fn same(a: &str, b: &str) -> bool {
    let ((a, an), (b, bn)) = (names(a), names(b));
    if !an.is_empty() && !bn.is_empty() && an.is_disjoint(&bn) { return false; }
    let (both, less, more) = (a.intersection(&b).count(), a.len().min(b.len()), a.len().max(b.len()));
    match less { 0 => false, 1 => both == 1 && more <= 4, _ => both >= 2 && both * 5 >= less * 3 }
}

/// Something the page said before, or says now in another part.
#[derive(Debug, Clone, PartialEq)]
pub struct Told { pub key: String, pub title: String, pub kind: Option<Kind> }

/// Whether a story was told: the story itself, or the same event in other words. One thing may come again: what had only its day
/// is out now.
pub fn repeats(key: &str, title: &str, kind: Option<Kind>, told: &[Told]) -> bool {
    told.iter().any(|t| t.key == key || (same(&t.title, title) && !(t.kind == Some(Kind::Date) && kind == Some(Kind::Out))))
}

/// All that the pages of the last two weeks said, for `repeats`. A shop's price is no news of the game itself.
pub fn told(before: &Before) -> Vec<Told> { before.iter().flat_map(|(k, (_, s))| telling(k, &s.line, &s.title)).collect() }
/// The same for one story: by its line on the page and by its source's own headline.
pub fn telling(key: &str, line: &str, title: &str) -> Vec<Told> {
    if ["sale ", "free ", "money"].iter().any(|p| key.starts_with(p)) { return vec![]; }
    let kind = kind_in(key);
    [line, title].into_iter().filter(|t| !t.is_empty()).map(|t| Told { key: key.into(), title: t.into(), kind }).collect()
}
/// A story's name in the saved file says that it had only its day: "t:date:https://…".
fn kind_in(key: &str) -> Option<Kind> { key.starts_with("t:date:").then_some(Kind::Date) }
fn key(kind: Kind, of: &str) -> String { format!("t:{}:{of}", if kind == Kind::Date { "date" } else { "is" }) }

/// A headline that is big. `sure`: a list that people keep says so, and one source is enough.
#[derive(Debug, Clone, PartialEq)]
pub struct Big { pub raw: Raw, pub kind: Kind, pub sure: bool, pub open: bool }

/// What is big stands before all others.
const GREAT: u32 = 1000;
/// So many of one newsroom stand before the others have their turn.
const TURN: usize = 2;
/// The best of one topic, `most` of them, one story for one event and nothing that was told: first what is big, told by a sure list or by two
/// newsrooms, then the other headlines, the newest first and from all newsrooms in turns.
/// `likes`: a story about something the user likes goes before one that is as big.
pub fn pick(all: Vec<Big>, told: &[Told], most: usize, likes: &[String]) -> Vec<Big> {
    let mut groups: Vec<Vec<Big>> = vec![];
    for b in all {
        match groups.iter_mut().find(|g| g.iter().any(|x| x.raw.url == b.raw.url || same(&x.raw.title, &b.raw.title))) { Some(g) => g.push(b), None => groups.push(vec![b]) }
    }
    let rooms = |g: &[Big]| g.iter().map(|b| b.raw.source.trim_end_matches(", via Wikipedia")).collect::<BTreeSet<_>>().len();
    let mut good: Vec<(u32, Big)> = groups.into_iter().filter_map(|g| {
        let (n, sure) = (rooms(&g), g.iter().any(|b| b.sure));
        // each headline of the event is held against what was told: another one may have the words of last week
        if g.iter().any(|b| repeats(&b.raw.key, &b.raw.title, Some(b.kind), told)) { return None; }
        let first = g.iter().map(|b| b.kind).find(|k| *k != Kind::News).unwrap_or(Kind::News);
        let great = first != Kind::News && (n > 1 || sure);
        let weight = if great { GREAT } else { 0 } + n as u32 * 30 + g.iter().map(|b| b.raw.weight).max().unwrap_or(0) + if [Kind::Date, Kind::News].contains(&first) { 0 } else { 20 } + if g.iter().any(|b| !b.raw.url.starts_with("https://github.com/") && super::taste::hit(likes, &b.raw.title).is_some()) { 40 } else { 0 };
        let names: Vec<String> = g.iter().map(|b| b.raw.source.clone()).collect::<BTreeSet<_>>().into_iter().collect();
        let mut one = g.iter().find(|b| b.sure).unwrap_or(&g[0]).clone();
        if one.raw.text.is_empty() { one.raw.text = g.iter().filter(|b| b.open == one.open).map(|b| b.raw.text.clone()).max_by_key(String::len).unwrap_or_default(); }
        if one.raw.picture.is_none() { one.raw.picture = g.iter().find_map(|b| b.raw.picture.clone()); }
        if n > 1 { one.raw.text = format!("{} Told by {}.", one.raw.text, names.join(" and ")).trim().to_string(); }
        one.raw.weight = weight;
        if one.kind == Kind::News { one.kind = first; }
        Some((weight, one))
    }).collect();
    good.sort_by_key(|g| std::cmp::Reverse(g.0)); // stable: the order of the sources stays within one weight
    let mut had: BTreeMap<String, usize> = BTreeMap::new();
    let (first, more): (Vec<_>, Vec<_>) = good.into_iter().partition(|(w, b)| *w >= GREAT || b.sure || { let k = had.entry(b.raw.source.clone()).or_default(); *k += 1; *k <= TURN });
    first.into_iter().chain(more).take(most).map(|g| g.1).collect()
}

// ---- The sources ----

/// What the topics that are due found: the big ones of each, not yet compared with the page, and who did not answer.
#[derive(Default)]
pub struct Found { pub of: BTreeMap<&'static str, Vec<Big>>, pub fails: Vec<(&'static str, String)>, /** topics with one source at least that answered */ pub heard: BTreeSet<&'static str> }

/// The answers of the sources as they came.
#[derive(Default)]
pub struct Got { feeds: Vec<(&'static Feed, R<Vec<Entry>>)>, anime: Option<R<Vec<Big>>>, series: Option<R<Vec<Big>>> }

/// Asks the sources of these topics, all at once and each one once.
pub fn fetch(due: &[&'static Topic], now: DateTime<Local>) -> Got {
    let day = now.date_naive();
    let mut feeds: Vec<&'static Feed> = vec![];
    for f in due.iter().flat_map(|t| t.feeds) { if !feeds.iter().any(|x| x.file == f.file) { feeds.push(f); } }
    let is_due = |id: &str| due.iter().any(|t| t.id == id);
    std::thread::scope(|t| {
        let anime = is_due("anime").then(|| t.spawn(move || anilist(day)));
        let series = is_due("films").then(|| t.spawn(move || tvmaze(day)));
        let jobs: Vec<_> = feeds.iter().map(|f| t.spawn(move || get(f.file, f.url, 6).map(|x| entries(&x)).and_then(|l| if l.is_empty() { Err("no stories".to_string()) } else { Ok(l) }))).collect();
        let feeds = feeds.iter().zip(jobs).map(|(f, j)| (*f, j.join().unwrap_or(Err("stopped".into())))).collect();
        let own = |h: Option<std::thread::ScopedJoinHandle<R<Vec<Big>>>>| h.map(|h| h.join().unwrap_or(Err("stopped".into())));
        Got { feeds, anime: own(anime), series: own(series) }
    })
}

/// What is big in the answers. `wiki` is what Wikipedia's front page and lists have today; None when they did not come.
pub fn sort(due: &[&'static Topic], got: Got, wiki: Option<&[Raw]>, now: DateTime<Local>) -> Found {
    let day = now.date_naive();
    let mut out = Found::default();
    for (id, name, own) in [("anime", "AniList", got.anime), ("films", "TVmaze", got.series)] {
        match own { Some(Ok(l)) => { out.heard.insert(id); out.of.entry(id).or_default().extend(l); } Some(Err(e)) => out.fails.push((id, super::miss(name, &e))), None => {} }
    }
    let mut missed = BTreeSet::new(); // a feed that two topics read is named in the log once
    for t in due {
        let list = out.of.entry(t.id).or_default();
        if let Some(w) = wiki { out.heard.insert(t.id); list.extend(w.iter().filter(|r| has(&small(&format!("{} {}", r.title, r.key)), t.words)).filter_map(|r| from_wiki(r, t, day))); }
        for (f, r) in got.feeds.iter().filter(|(f, _)| t.feeds.iter().any(|x| x.file == f.file)) {
            match r {
                Ok(l) => { out.heard.insert(t.id); list.extend(l.iter().enumerate().filter_map(|(i, e)| from_feed(e, i, f, t, now))); }
                Err(e) => { if missed.insert(f.file) { super::miss(f.name, e); } out.fails.push((t.id, f.name.into())); }
            }
        }
    }
    out
}

/// What is no news in any newsroom: a review, a list, an advert, a column with the name of its writer, a page that follows a match.
fn chaff(title: &str, url: &str) -> bool {
    const NO: [&str; 56] = ["review", "reviews", "how to", "deal", "deals", "discount", "discounts", "coupon", "quiz", "podcast", "ranked", "recap", "hands on", "wordle", "crossword", "horoscope", "newsletter", "sponsored", "giveaway", "gift guide", "black friday", "opinion", "recipe", "recipes", "as it happened", "live updates", "live blog", "letters", "in pictures", "photos of the day", "obituary", "you should", "you need", "you can", "your", "tips", "watch along", "fixtures", "explained", "q a", "bonus code", "promo code", "promotion", "cheat sheet", "where to watch", "preview", "of the week", "next week on", "this week s", "set of the day", "figure of the day", "daily update", "sale discounts", "percent off", "time capsule", "scorecard"];
    const STARTS: [&str; 18] = ["best", "top", "how", "why", "what", "when", "where", "which", "who", "is", "are", "can", "should", "watch", "listen", "every", "meet", "inside"];
    let t = small(title);
    let mut w = t.split_whitespace();
    let (first, second) = (w.next().unwrap_or_default(), w.next().unwrap_or_default());
    let list = first.len() < 4 && first.bytes().all(|b| b.is_ascii_digit()) && !["million", "billion", "years"].contains(&second);
    title.trim_end().ends_with('?') || title.contains(" | ") || second.is_empty() || STARTS.contains(&first) || list || has(&t, &NO) || t.ends_with(" live ") || t.contains(" % off ") || title.contains("% off")
        || ["/videos/", "/sounds/", "/live/", "/audio/", "/commentisfree/", "/gallery/", "/picture/", "/reviews/", "/review/", "/deals/"].iter().any(|p| url.contains(p))
}
/// So old may a headline be that is not big, in hours: a small newsroom writes twice a week.
const FRESH: i64 = 10 * 24;

/// A headline of a newsroom about the topic: a big one of the last two days, or any news of the last ten. `place` is where it stands in the feed.
fn from_feed(e: &Entry, place: usize, f: &Feed, t: &Topic, now: DateTime<Local>) -> Option<Big> {
    let age = e.at.map_or(TimeDelta::zero(), |at| now.signed_duration_since(at));
    if age > TimeDelta::hours(FRESH) || age < TimeDelta::hours(-2) || !(f.whole || has(&small(&e.title), t.words)) { return None; }
    let title = plain(&e.title, 200);
    let url = bare(&e.link)?;
    let kind = big(&title, now.date_naive()).filter(|k| t.takes.contains(k) && age <= TimeDelta::hours(48) && !has(&small(&title), &["discount", "discounts", "coupon"])).or_else(|| (!chaff(&title, &url)).then_some(Kind::News))?;
    // the newest first, and what the newsroom itself puts on top; one without a time counts as two days old
    let weight = (FRESH - if e.at.is_some() { age.num_hours().max(0) } else { 48 }) as u32 / 8 + 10u32.saturating_sub(place as u32);
    let text = net::sentences(&e.text(700), 4, 240).into_iter().filter(|l| !l.ends_with("Read more") && !l.to_lowercase().contains("appeared first on")).collect::<Vec<_>>().join(" ");
    Some(Big { raw: Raw { id: net::id("t", &url), key: key(kind, &url), url, source: f.name.into(), topic: String::new(), title, text, picture: e.picture.clone(), weight }, kind, sure: false, open: f.open && !bbc(&e.link) })
}

/// A line of Wikipedia: people there chose it already.
fn from_wiki(r: &Raw, t: &Topic, day: NaiveDate) -> Option<Big> {
    let kind = big(&r.title, day).filter(|k| t.takes.contains(k))?;
    Some(Big { raw: Raw { id: net::id("t", &r.url), key: key(kind, &r.url), topic: String::new(), weight: 50, ..r.clone() }, kind, sure: true, open: true })
}

// AniList: every season it is told how many people follow a title. No account and no name goes there.
/// So many people have it in their list when a new season is big.
const FOLLOWED: u64 = 40_000;
fn anilist(day: NaiveDate) -> R<Vec<Big>> {
    let n = |d: NaiveDate| d.year() * 10000 + d.month() as i32 * 100 + d.day() as i32;
    let query = "query($a:FuzzyDateInt,$b:FuzzyDateInt){Page(perPage:30){media(type:ANIME,isAdult:false,genre_not_in:[\"Hentai\",\"Ecchi\"],format_in:[TV,ONA,MOVIE],startDate_greater:$a,startDate_lesser:$b,sort:POPULARITY_DESC){title{english romaji} startDate{year month day} popularity episodes genres format siteUrl bannerImage}}}";
    let v = json(&net::ask("t-anilist.json", "https://graphql.anilist.co", &obj!({ "query": query, "variables": { "a": n(day - Days::new(2)), "b": n(day + Days::new(1)) } }).to_string(), 2)?)?;
    v["data"]["Page"]["media"].as_array().map(|l| l.iter().filter_map(|m| season(m, day)).collect()).ok_or("no list".into())
}
fn season(m: &Value, day: NaiveDate) -> Option<Big> {
    if m["isAdult"] == true || m["popularity"].as_u64()? < FOLLOWED { return None; }
    let d = |k: &str| m["startDate"][k].as_u64().map(|n| n as u32);
    let at = NaiveDate::from_ymd_opt(d("year")? as i32, d("month")?, d("day")?).filter(|d| (0..=1).contains(&(day - *d).num_days()))?;
    let name = plain(m["title"]["english"].as_str().or(m["title"]["romaji"].as_str())?, 120);
    let url = bare(m["siteUrl"].as_str()?)?;
    let film = m["format"] == "MOVIE";
    let genres = m["genres"].as_array().into_iter().flatten().filter_map(Value::as_str).take(3).collect::<Vec<_>>().join(", ");
    let text = [m["episodes"].as_u64().filter(|_| !film).map(|n| format!("It has {n} episodes.")), (!genres.is_empty()).then(|| format!("Its kinds: {}.", plain(&genres, 80))), m["popularity"].as_u64().map(|p| format!("About {} people on AniList follow it.", thousands(p)))].into_iter().flatten().collect::<Vec<_>>().join(" ");
    Some(made(url, "AniList", format!("{name} {}.", came(film, at == day)), text, m["bannerImage"].as_str().and_then(net::link), 60))
}
fn came(film: bool, today: bool) -> &'static str { match (film, today) { (true, true) => "is out today", (true, false) => "came out yesterday", (false, true) => "starts today", (false, false) => "started yesterday" } }
/// "52,000", rounded: it changes every minute.
fn thousands(n: u64) -> String { format!("{},000", (n + 500) / 1000) }

// TVmaze: its plan of a day, for streaming and for television. `weight` says how many people look at a series there, 100 at most.
const LOVED: i64 = 95;
fn tvmaze(day: NaiveDate) -> R<Vec<Big>> {
    let (mut out, mut last) = (vec![], None);
    for d in [day, day - Days::new(1)] {
        for (file, base, more) in [("web", "https://api.tvmaze.com/schedule/web", None), ("us", "https://api.tvmaze.com/schedule", Some(("country", "US")))] {
            let date = d.to_string();
            let words: Vec<(&str, &str)> = [("date", date.as_str())].into_iter().chain(more).collect();
            match get(&format!("t-tvmaze-{file}-{}.json", if d == day { "0" } else { "1" }), &with(base, &words), 8).and_then(|t| json(&t)) {
                Ok(v) => out.extend(v.as_array().into_iter().flatten().filter_map(|e| start(e, d == day))),
                Err(e) => last = Some(e),
            }
        }
    }
    match last { Some(e) if out.is_empty() => Err(e), _ => Ok(out) }
}
/// The first episode of a season of a series that many people love. Anime has its own topic.
fn start(e: &Value, today: bool) -> Option<Big> {
    let show = if e["show"].is_object() { &e["show"] } else { &e["_embedded"]["show"] };
    if e["number"].as_u64()? != 1 || show["weight"].as_i64()? < LOVED || !matches!(show["type"].as_str(), Some("Scripted" | "Animation")) || show["language"] == "Japanese" { return None; }
    let name = plain(show["name"].as_str()?, 120);
    let line = match e["season"].as_u64()? { 1 => format!("{name}, a new series, {}.", came(false, today)), n => format!("Season {n} of {name} {}.", came(false, today)) };
    let on = plain(show["webChannel"]["name"].as_str().or(show["network"]["name"].as_str()).unwrap_or_default(), 60);
    let genres = show["genres"].as_array().into_iter().flatten().filter_map(Value::as_str).take(3).collect::<Vec<_>>().join(", ");
    let text = [(!on.is_empty()).then(|| format!("It is on {on}.")), (!genres.is_empty()).then(|| format!("Its kinds: {}.", plain(&genres, 80)))].into_iter().flatten().collect::<Vec<_>>().join(" ");
    Some(made(bare(show["url"].as_str()?)?, "TVmaze", line, text, None, 40))
}
/// A line this app wrote itself from a number and a name: it needs no Claude.
fn made(url: String, source: &str, title: String, text: String, picture: Option<String>, weight: u32) -> Big {
    Big { raw: Raw { id: net::id("t", &url), key: key(Kind::Out, &format!("{url} {}", cut(&title, 60))), url, source: source.into(), topic: String::new(), title, text, picture, weight }, kind: Kind::Out, sure: true, open: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate { s.parse().unwrap() }
    fn today() -> NaiveDate { d("2026-12-22") }
    fn now() -> DateTime<Local> { today().and_hms_opt(8, 0, 0).unwrap().and_local_timezone(Local).unwrap() }
    fn story(source: &str, title: &str, sure: bool) -> Big {
        let url = format!("https://{}.example/{}", source.to_lowercase().replace(' ', ""), title.to_lowercase().replace(' ', "-"));
        let kind = big(title, today()).unwrap_or_else(|| panic!("{title}"));
        Big { raw: Raw { id: net::id("t", &url), key: key(kind, &url), url, source: source.into(), title: title.into(), ..Raw::default() }, kind, sure, open: false }
    }
    fn lines(l: &[Big]) -> Vec<&str> { l.iter().map(|b| b.raw.title.as_str()).collect() }

    #[test]
    fn only_what_is_out_dated_won_or_a_record_is_big() {
        use Kind::*;
        for (title, kind) in [
            ("Paper Lantern Season 3 starts today", Out), ("Moss Kingdom 2 is out now on PC", Out), ("Otter unveils the Pebble 5 phone", Out), ("Sample Probe lands on an asteroid", Out), ("Copper Cart launches December 21", Out),
            ("Moss Kingdom 2 launches March 5, 2027", Date), ("Paper Lantern Anime Reveals April 5 Premiere", Date), ("The Glass Coast returns in spring 2027", Date), ("Harbour Cats film delayed to 2028", Date), ("Moss Kingdom 2 release date announced", Date), ("Silver Orchard premieres 9 January", Date),
            ("Ana Exemplo wins the Sample Prize for literature", Prize), ("The Quiet Orchard won Game of the Year", Prize), ("Sampleland beats Exampleland 2–1 in the final", Prize), ("Sampleton win the League Cup", Prize), ("2026 Sample Cup: Sampleton lifts the trophy", Prize),
            ("The Glass Coast breaks the box office record", Record), ("Moss Kingdom passes 10 million copies sold", Record), ("2026 is the hottest year on record", Record),
        ] { assert_eq!(big(title, today()), Some(kind), "{title}"); }
        for small in ["", "?", "Review: Moss Kingdom 2 is out now", "10 games to play over the holidays", "Best phones released this year", "When does The Glass Coast return?", "How the Sample Prize is won", "Sampleton want to win the League Cup", "Nominations for the Sample Awards are out now",
            "Moss Kingdom 2 could launch in March", "Harbour Cats gets a new trailer", "Otter releases statement about its phone", "Singer signs a record deal", "Copper Cart launched on March 5, 2024", "Exampton sack their manager", "Rumour: Pebble 6 launches in May", "The day in pictures"] { assert_eq!(big(small, today()), None, "{small}"); }
    }

    #[test]
    fn a_day_is_read_with_the_year_it_must_have() {
        assert_eq!(when("Out January 9", today()), Some(When::On(d("2027-01-09"))));
        assert_eq!(when("Out 9th January 2028", today()), Some(When::On(d("2028-01-09"))));
        assert_eq!(when("Out December 24", d("2027-01-03")), Some(When::On(d("2026-12-24"))));
        assert_eq!((when("In March", today()), when("It may come", today()), when("Out May 5", today())), (Some(When::Later), None, Some(When::On(d("2027-05-05")))));
        assert_eq!((when("31 February", today()), when("Season 2", today()), when("Out in 2027", today())), (None, None, Some(When::Later)));
    }

    #[test]
    fn one_event_is_known_in_the_words_of_two_newsrooms() {
        for (a, b) in [
            ("Moss Kingdom 2 launches March 5, 2027", "Moss Kingdom 2 gets a March release date"), ("Paper Lantern Season 3 Anime Reveals April 5 Premiere", "'Paper Lantern' 3rd Season Premieres on April 5"), ("Paper Lantern III is out now", "Paper Lantern 3 launches today"),
            ("Sampleton beat Exampton to win Sample League Cup", "Sampleton win League Cup final as Exampton fade late"), ("Ana Exemplo wins the Nobel Prize in literature", "Nobel literature prize goes to Ana Exemplo"), ("Big Sample Two", "Big Sample Two launches today"), ("Sampleton 3-1 Exampton: Cup final report", "Sampleton beat Exampton in Cup final"),
        ] { assert!(same(a, b) && same(b, a), "{a} | {b}"); }
        for (a, b) in [
            ("Lantern Quest 2 is out now", "Lantern Quest 3 is out now"), ("Moss Kingdom 2 launches March 5", "Copper Cart launches March 5"), ("Ana Exemplo wins the Nobel Prize in physics", "Bruno Modelo wins the Nobel Prize in medicine"), ("Season 2 starts today", "Season 2 starts today"), ("", "Moss Kingdom"), ("The Glass Coast returns", "The Quiet Coast returns"),
        ] { assert!(!same(a, b), "{a} | {b}"); }
    }

    #[test]
    fn nothing_that_was_told_comes_again() {
        let told = telling("t:is:https://a.example/1", "The game Moss Kingdom 2 is here.", "Moss Kingdom 2 is out now");
        assert!(repeats("t:is:https://a.example/1", "Something else", None, &told), "the story itself");
        assert!(repeats("x", "Moss Kingdom 2 launches today on PC", Some(Kind::Out), &told), "another newsroom");
        assert!(!repeats("x", "Moss Kingdom 3 launches today on PC", Some(Kind::Out), &told));
        // its day was told last week. That it is out is news, that it has a day is not
        let dated = telling("t:date:https://a.example/2", "", "Copper Moon launches December 22");
        assert!(!repeats("x", "Copper Moon is out now", Some(Kind::Out), &dated) && repeats("x", "Copper Moon gets a release date", Some(Kind::Date), &dated));
        assert!(!repeats("x", "Copper Moon is out now", Some(Kind::Out), &telling("sale 1 £5", "Copper Moon", "")), "a sale is no news of the game");
        // a story of another part, with only the line that the page had
        assert!(repeats("x", "Sampleland beats Exampleland in the Sample Cup final", None, &telling("2026 Sample Cup", "Sampleland wins the Sample Cup against Exampleland.", "")));
    }

    #[test]
    fn a_story_needs_two_newsrooms_or_a_list_that_people_keep() {
        let all = || vec![story("One", "Copper Cart is out now", false), story("One", "Moss Kingdom 2 launches March 5, 2027", false), story("Two", "Moss Kingdom 2 gets a March release date", false), story("AniList", "Paper Lantern Season 3 starts today.", true),
            story("One", "Harbour Lights breaks the sales record", false), story("One", "Harbour Lights sets sales record in a week", false)];
        let p = pick(all(), &[], 6, &[]);
        assert_eq!(lines(&p), ["Moss Kingdom 2 launches March 5, 2027", "Paper Lantern Season 3 starts today.", "Copper Cart is out now", "Harbour Lights breaks the sales record"], "one newsroom twice is one newsroom");
        assert!(p[0].raw.text.ends_with("Told by One and Two."));
        assert_eq!(pick(all(), &[], 1, &[]).len(), 1);
        // the other newsroom's words were on the page last week: the whole event is known
        let told = telling("t:date:x", "", "Moss Kingdom 2 gets a March release date");
        assert_eq!(lines(&pick(all(), &told, 6, &[]))[0], "Paper Lantern Season 3 starts today.");
        assert!(!lines(&pick(all(), &told, 6, &[])).iter().any(|l| l.contains("Moss")));
        assert!(pick(vec![], &told, 2, &[]).is_empty());
    }

    #[test]
    fn the_rest_of_the_room_has_the_newest_headlines_and_no_adverts() {
        for no in ["Copper Cart review", "10 cakes to bake", "Why cats sleep", "Is the Pebble 5 good?", "Pebble 5 is 40% off", "The town must change | Ana Exemplo", "Sampleton v Exampton – live", "Lemon cake recipe", ""] { assert!(chaff(no, "https://a.example/1"), "{no}"); }
        for yes in ["Sampleton sack their manager", "Otter plans a cheaper phone for 2028", "Two new frogs live in Sampleland"] { assert!(!chaff(yes, "https://a.example/1") && chaff(yes, "https://a.example/videos/1"), "{yes}"); }
        let news = |source: &str, title: &str, weight| { let mut b = story("One", "Copper Cart is out now", false); b.raw = Raw { id: title.into(), key: title.into(), url: format!("https://a.example/{title}"), source: source.into(), title: title.into(), weight, ..b.raw }; b.kind = Kind::News; b };
        let l = || vec![news("One", "Apples grow early", 40), news("One", "Bears wake late", 39), news("One", "Clocks turn slower", 38), news("Two", "Doves visit Sampleton", 5), story("AniList", "Paper Lantern Season 3 starts today.", true)];
        assert_eq!(lines(&pick(l(), &[], 9, &[])), ["Paper Lantern Season 3 starts today.", "Apples grow early", "Bears wake late", "Doves visit Sampleton", "Clocks turn slower"]);
        assert_eq!(lines(&pick(l(), &[], 2, &["doves".into()]))[1], "Doves visit Sampleton", "what Demo likes goes first");
    }

    #[test]
    fn a_topic_that_is_off_is_never_asked_for() {
        let first = wanted(&Value::Null, &["brazil", "uk"]);
        assert_eq!(first, ["one", "world", "brazil", "uk", "ai", "github", "anime", "games"]);
        assert_eq!(wanted(&obj!(["f1", "news", "f1", "gossip", 5]), &["us"]), ["f1", "one", "world", "us"]);
        assert!(wanted(&obj!([]), &["us"]).is_empty());
        assert!(valid(&obj!([])) && valid(&obj!(["f1", "news"])) && !valid(&obj!(["f1", "f1"])) && !valid(&obj!(["gossip"])) && !valid(&obj!("f1")) && !valid(&Value::Null));
        let got = fetch(&[topic("anime").unwrap()], now());
        assert_eq!(got.feeds.iter().map(|f| f.0.name).collect::<Vec<_>>(), ["Anime News Network", "MyAnimeList", "Crunchyroll News", "Anime Corner"]);
        assert!(got.anime.is_some() && got.series.is_none());
        let none = fetch(&[], now());
        assert!(none.feeds.is_empty() && none.anime.is_none() && none.series.is_none());
        // a feed that two topics read is asked once
        let two = fetch(&[topic("tech").unwrap(), topic("phones").unwrap()], now());
        assert_eq!(two.feeds.iter().map(|f| f.0.file).collect::<BTreeSet<_>>().len(), two.feeds.len());
    }

    #[test]
    fn the_sources_are_read() {
        let due: Vec<&Topic> = ["anime", "games", "films", "football", "books"].iter().map(|t| topic(t).unwrap()).collect();
        let cup = Raw { title: "2026 Sample Cup: Sampleland beats Exampleland 2–1 in the final of the FIFA tournament.".into(), url: "https://a.example/cup".into(), source: "ESPN, via Wikipedia".into(), ..Raw::default() };
        let mut f = sort(&due, fetch(&due, now()), Some(&[cup]), now());
        let mut of = |t: &str| lines(&pick(f.of.remove(t).unwrap(), &[], 9, &[])).iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(of("anime"), ["Copper Moon Season 2 starts today.", "Mizu no Machi came out yesterday.", "Paper Lantern Season 3 Anime Reveals April 5 Premiere", "Harbour Cats Manga Gets New Character Visual", "Silver Orchard Anime Premieres January 9"], "the sure list, what two newsrooms have, then the newest headlines");
        let games = of("games");
        assert_eq!(games[..2], ["Big Sample Two is out now", "Moss Kingdom 2 launches March 5, 2027"], "what two newsrooms have stands first: {games:?}");
        assert_eq!(of("films"), ["Season 4 of The Glass Coast starts today.", "Night Ferry, a new series, started yesterday."]);
        assert_eq!(of("football"), ["Sampleton beat Exampton to win Sample League Cup", "2026 Sample Cup: Sampleland beats Exampleland 2–1 in the final of the FIFA tournament.", "Exampton sack their manager"]);
        assert!(of("books").is_empty() && f.heard.contains("books"), "Wikipedia answered, so there is nothing big: {:?}", f.fails);
        assert_eq!(f.fails.iter().filter(|x| x.0 == "books").map(|x| x.1.as_str()).collect::<BTreeSet<_>>(), ["BBC News", "The Guardian", "Literary Hub"].into());
        // without Wikipedia nobody answered for books
        assert!(!sort(&due, fetch(&due, now()), None, now()).heard.contains("books"));
    }
}
