//! The many ways in which something goes wrong around an embassy.
//!
//! [`TroubleKind`] decides what can be answered; the tales here decide what happened. Each
//! belongs to one side of the matter, and may ask for a part of the world and for warm or
//! cold relations. Every tale is invented: no person, firm or real affair is named, and
//! places are described only by what many countries there have.
use super::*;
use TroubleKind as K;

/// Whose embassy or citizen it is, seen from the player's desk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    /// Ours, in their country.
    Abroad,
    /// Theirs, in our country.
    Home,
}
/// How the two governments must stand for the tale to make sense.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mood {
    Any,
    Warm,
    Cold,
}
impl Mood {
    pub(super) fn fits(self, opinion: i32) -> bool {
        match self {
            Self::Any => true,
            Self::Warm => opinion >= 25,
            Self::Cold => opinion <= -10,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Tale {
    /// Kept in saved campaigns; never reuse one for another tale.
    pub(super) id: &'static str,
    pub(super) kind: TroubleKind,
    pub(super) side: Side,
    /// Regions of the other country; empty for anywhere.
    pub(super) places: &'static [&'static str],
    pub(super) mood: Mood,
    /// What people remember of it, after "the matter of".
    pub(super) about: &'static str,
    /// `{them}` is the other country.
    pub(super) text: &'static str,
}
const ANYWHERE: &[&str] = &[];
const WEST: &[&str] = &["europe", "north_america", "oceania"];
const EUROPE: &[&str] = &["europe"];
const COLD_LANDS: &[&str] = &["europe", "eurasia", "north_america"];
const EURASIA: &[&str] = &["eurasia"];
const DRY_LANDS: &[&str] = &["middle_east", "north_africa"];
const ASIA: &[&str] = &["south_asia", "southeast_asia", "east_asia"];
const EAST_ASIA: &[&str] = &["east_asia"];
const TROPICS: &[&str] = &[
    "africa",
    "southeast_asia",
    "south_asia",
    "latin_america",
    "caribbean",
];
const LATIN: &[&str] = &["latin_america", "caribbean"];
const AFRICA: &[&str] = &["africa"];
const SEAS: &[&str] = &["oceania", "caribbean", "southeast_asia"];

const fn tale(
    id: &'static str,
    kind: TroubleKind,
    side: Side,
    places: &'static [&'static str],
    mood: Mood,
    about: &'static str,
    text: &'static str,
) -> Tale {
    Tale {
        id,
        kind,
        side,
        places,
        mood,
        about,
        text,
    }
}
use Mood::{Any, Cold, Warm};
use Side::{Abroad, Home};

#[rustfmt::skip]
pub(super) const TALES: &[Tale] = &[
    // ---- Spies: ours caught there -------------------------------------------------
    tale("spy_evening_news", K::Spies, Abroad, ANYWHERE, Any, "the officer with the list of names",
        "{them} has caught a member of your embassy staff with cash and a list of names. The arrest is on their evening news."),
    tale("spy_ferry", K::Spies, Abroad, SEAS, Any, "the bag on the ferry",
        "Customs officers in {them} opened the bag of a member of your embassy staff on a ferry. It held harbour plans that no tourist needs."),
    tale("spy_snowmobile", K::Spies, Abroad, COLD_LANDS, Any, "the officer in the snow",
        "A member of your embassy staff in {them} was found in the snow, forty kilometres from any road, next to a radio mast and a broken antenna."),
    tale("spy_market", K::Spies, Abroad, TROPICS, Any, "the notes under the fruit",
        "A trader in {them} grew suspicious of a customer who bought the same basket every Tuesday. Under the fruit the police found notes in the hand of your second secretary."),
    tale("spy_library", K::Spies, Abroad, ANYWHERE, Any, "the borrowed library books",
        "A member of your embassy staff in {them} borrowed the same six library books every month, and so did a clerk from their defence ministry. The librarian has told the police."),
    tale("spy_choir", K::Spies, Abroad, WEST, Warm, "the spy in the choir",
        "A member of your embassy staff in {them} joined a church choir to be near an official who sings bass. The official has now told the police, and the choir."),
    tale("spy_oil_plan", K::Spies, Abroad, DRY_LANDS, Any, "the plans in the menu",
        "A clerk at the oil ministry of {them} was arrested at lunch with your commercial officer. The plans of a pipeline were in the menu."),
    tale("spy_lost_phone", K::Spies, Abroad, ASIA, Any, "the telephone in the taxi",
        "Your press officer in {them} left a telephone in a taxi. The driver handed it in, and the police read the messages before they called the embassy."),
    // ---- Spies: theirs caught here ------------------------------------------------
    tale("spy_paid_clerk", K::Spies, Home, ANYWHERE, Any, "the clerk who sold papers",
        "Your security service has caught a member of the embassy staff of {them} paying a clerk for papers. Nobody else knows yet."),
    tale("spy_dentist", K::Spies, Home, ANYWHERE, Any, "the dentist of the generals",
        "Half of your generals went to the same dentist. The dentist was paid by a member of the embassy staff of {them}, and asked questions when nobody could answer. Your security service has caught them both."),
    tale("spy_night_school", K::Spies, Home, ANYWHERE, Any, "the language lessons",
        "A language teacher from the embassy of {them} gave free lessons to officers of your army. The homework was to describe their work. One of them has reported it."),
    tale("spy_windows", K::Spies, Home, WEST, Any, "the window cleaner",
        "The window cleaner of three of your ministries was paid by an officer of the embassy of {them}, and photographed whatever lay on the desks. Your security service has now caught the officer with the camera."),
    tale("spy_old_friend", K::Spies, Home, ANYWHERE, Warm, "the trade officer with too many friends",
        "The trade officer of {them}, a guest at half the dinner tables of your cabinet, has been asking young officials for drafts. Your service has it on tape."),
    tale("spy_park_bench", K::Spies, Home, EURASIA, Any, "the park bench",
        "Your service watched a park bench for six weeks. This morning a member of the embassy staff of {them} reached under it and found your officers instead."),
    tale("spy_harvest", K::Spies, Home, ASIA, Any, "the seeds in the coat",
        "An agricultural officer from the embassy of {them} was stopped at a research station with seeds sewn into a coat. The station belongs to your ministry of defence."),
    // ---- Asylum: somebody in our house --------------------------------------------
    tale("asylum_wall", K::Asylum, Abroad, ANYWHERE, Any, "the dissident on the embassy wall",
        "A dissident has climbed the wall of your embassy in {them} and asks for asylum. Their police are parked outside."),
    tale("asylum_pianist", K::Asylum, Abroad, COLD_LANDS, Any, "the pianist who did not go home",
        "After a concert at your embassy in {them}, the pianist did not go home. The piano has been collected. The pianist has not."),
    tale("asylum_judge", K::Asylum, Abroad, ANYWHERE, Any, "the judge with one suitcase",
        "A judge who refused to sign a sentence has walked into your embassy in {them} with one suitcase and asks for asylum. The street has been closed since noon."),
    tale("asylum_actor", K::Asylum, Abroad, ANYWHERE, Any, "the actor in costume",
        "An actor left a theatre in {them} in the middle of a play, crossed the street and asked for asylum in your embassy, still dressed as a king. The police are looking for a crown."),
    tale("asylum_printer", K::Asylum, Abroad, ASIA, Any, "the printer without shoes",
        "A printer ran past the guards of your embassy in {them} at breakfast, with a box of banned newspapers and no shoes, and asks for asylum. Soldiers now stand on the pavement."),
    tale("asylum_goalkeeper", K::Asylum, Abroad, LATIN, Any, "the goalkeeper",
        "The goalkeeper of the national team has asked your embassy in {them} for asylum, two days before a match. The fans at the gate cannot agree on what they want."),
    tale("asylum_poet", K::Asylum, Abroad, DRY_LANDS, Any, "the poet in the library",
        "A poet has moved into the library of your embassy in {them}. Copies of the last poem are being passed around the capital, and the police want the author."),
    tale("asylum_officer", K::Asylum, Abroad, AFRICA, Any, "the officer who refused an order",
        "A young officer who refused an order asks for asylum in your embassy in {them}. The regiment has sent somebody to wait by the gate."),
    // ---- Asylum: somebody of ours in their house ------------------------------------
    tale("asylum_wanted", K::Asylum, Home, ANYWHERE, Any, "the dissident in their embassy",
        "A dissident you were looking for has walked into the embassy of {them} and will not come out."),
    tale("asylum_editor", K::Asylum, Home, ANYWHERE, Any, "the editor at the window",
        "The editor of a paper that you closed is living in the embassy of {them}. Every evening the editor waves from a window, and the crowd below grows."),
    tale("asylum_professor", K::Asylum, Home, WEST, Any, "the professor in the guest room",
        "A professor accused of slandering the state went to a reception at the embassy of {them} and stayed. The ambassador says that the guest room is free all year."),
    tale("asylum_dancer", K::Asylum, Home, ANYWHERE, Any, "the dancer",
        "The first dancer of your state ballet has asked for asylum in the embassy of {them}. Tonight's performance is sold out, and everybody knows why it is cancelled."),
    tale("asylum_pilot", K::Asylum, Home, ANYWHERE, Cold, "the pilot",
        "One of your air force pilots has taken refuge in the embassy of {them}. The ambassador offers to talk about the pilot. The pilot would like to talk about the aircraft."),
    // ---- A crowd at our gate --------------------------------------------------------
    tale("crowd_visas", K::Crowd, Abroad, TROPICS, Any, "the ten thousand visas",
        "Your embassy in {them} has refused ten thousand visas since spring. The families have come to ask why, several thousand of them, and the local police are slow to act."),
    tale("crowd_fishermen", K::Crowd, Abroad, SEAS, Any, "the fish at the gate",
        "Fishermen in {them} blame your trawlers for empty nets. They have tipped a season's worth of small fish over the gate of your embassy, and they are staying."),
    tale("crowd_farmers", K::Crowd, Abroad, WEST, Any, "the tractors",
        "Farmers in {them} say that your cheap imports are ruining them. Two hundred tractors stand around your embassy, and the police have been asked nicely to do nothing."),
    tale("crowd_mask", K::Crowd, Abroad, DRY_LANDS, Any, "the golden mask",
        "A museum in your country has put a golden mask from {them} on the posters of its new exhibition. {them} says that it was stolen a hundred years ago. Several thousand people are at the gate of your embassy."),
    tale("crowd_old_war", K::Crowd, Abroad, ANYWHERE, Cold, "a page in a school book",
        "A school book in your country tells an old quarrel with {them} from your side only. Students there have read it. Several thousand are at the gate of your embassy."),
    tale("crowd_factory", K::Crowd, Abroad, ASIA, Any, "the unpaid wages",
        "A factory owned by one of your companies in {them} has not paid wages for three months. The workers cannot find the owner, so they have come to your embassy."),
    tale("crowd_football", K::Crowd, Abroad, LATIN, Any, "a penalty in the last minute",
        "A referee from your country gave a penalty in the last minute against {them}. Several thousand people are explaining the rules to your embassy, with stones."),
    tale("crowd_mine", K::Crowd, Abroad, AFRICA, Any, "a bottle of orange water",
        "A river in {them} runs orange below a mine that one of your companies owns. The villages have walked for two days to show your ambassador a bottle of it."),
    tale("crowd_speech", K::Crowd, Abroad, ANYWHERE, Any, "an insult in parliament",
        "One of your members of parliament called {them} a failed country. The recording is on their radio every hour, and several thousand people are at the gate of your embassy."),
    tale("crowd_loan", K::Crowd, Abroad, ANYWHERE, Any, "the bank that closed",
        "One of your banks has closed its branches in {them} and kept the savings. Several thousand people are at the gate of your embassy with their bank books. The local police have accounts there too."),
    tale("crowd_film", K::Crowd, Abroad, ANYWHERE, Any, "a film with a stupid villain",
        "A film from your country has a villain who comes from {them}, and is stupid as well. It opened on Friday. Several thousand people are at the gate of your embassy to discuss it."),
    // ---- A crowd at theirs ------------------------------------------------------------
    tale("crowd_whales", K::Crowd, Home, ANYWHERE, Any, "a film about seabirds",
        "Thousands of your people are at the gate of the embassy of {them}. A film about the killing of seabirds by its fishing fleet was shown on Sunday. The ambassador asks for protection."),
    tale("crowd_prisoners", K::Crowd, Home, ANYWHERE, Cold, "the names read out at the gate",
        "Families have read out the names of political prisoners at the embassy of {them} every evening this month. Tonight several thousand people came to listen. The ambassador asks for protection."),
    tale("crowd_dumping", K::Crowd, Home, ANYWHERE, Any, "the welded gate",
        "Steelworkers say that cheap steel from {them} has cost them their jobs. They have welded the gate of its embassy shut. The ambassador is inside and asks for protection."),
    tale("crowd_exiles", K::Crowd, Home, EURASIA, Any, "the march of the exiles",
        "Exiles from {them} have marched on its embassy on the anniversary of an old deportation. A second crowd has come to stop them. The ambassador asks for protection."),
    tale("crowd_waste", K::Crowd, Home, ANYWHERE, Any, "the barrels on the beach",
        "A ship under the flag of {them} has lost barrels of chemicals near your coast. People from the beaches have brought some of them to its embassy. The ambassador asks for protection."),
    tale("crowd_students", K::Crowd, Home, ANYWHERE, Any, "the threatened students",
        "Students from {them} say that their embassy threatens the families of those who criticise it. Several thousand people now stand with them at its gate. The ambassador asks for protection."),
    tale("crowd_tomatoes", K::Crowd, Home, WEST, Warm, "a wall of tomatoes",
        "Your farmers have built a wall of tomatoes around the embassy of {them}, to protest against its subsidies. It is a friendly country and a hot day. The ambassador asks for protection."),
    // ---- Our diplomat's car, or worse ---------------------------------------------------
    tale("car_cyclist", K::Accident, Abroad, WEST, Any, "the cyclist",
        "One of your diplomats in {them} has run down a cyclist after a reception. The family wants a trial."),
    tale("car_rickshaw", K::Accident, Abroad, ASIA, Any, "the row of rickshaws",
        "A car of your embassy in {them} drove through a red light and into a row of rickshaws. Four drivers are in hospital, and the others have parked across the embassy gate. The families want a trial."),
    tale("car_boat", K::Accident, Abroad, SEAS, Any, "the speedboat",
        "Your naval officer in {them} took a speedboat out after dark and hit a fishing boat. A man lost a leg. The family wants a trial."),
    tale("car_hunt", K::Accident, Abroad, COLD_LANDS, Any, "a shot at a hunting party",
        "At a hunting party in {them}, your military officer shot a beater in the leg. The host is a minister and says that it was nobody's fault. The family says otherwise, and wants a trial."),
    tale("car_herd", K::Accident, Abroad, AFRICA, Any, "the herdsman and his cattle",
        "A car of your embassy in {them} left the road at night and killed a herdsman and eleven of his cattle. The village has kept the car. The family wants a trial."),
    tale("car_falcon", K::Accident, Abroad, DRY_LANDS, Any, "the race through the desert",
        "One of your diplomats raced a friend across the desert in {them} and drove through a camp. A child was hurt. The family wants a trial."),
    tale("car_wedding", K::Accident, Abroad, LATIN, Any, "the wedding procession",
        "An officer of your embassy in {them} drove into a wedding procession and then drove on. The bride's father is the mayor. The family wants a trial."),
    tale("car_bar", K::Accident, Abroad, ANYWHERE, Any, "a broken jaw",
        "The second secretary of your embassy in {them} broke a man's jaw in a bar, in an argument about a parking space. The family wants a trial."),
    tale("car_dog", K::Accident, Abroad, ANYWHERE, Any, "the dog of the military officer",
        "The dog of your military officer in {them} got out and bit a postman and two judges. One of the judges is in hospital. The family wants a trial."),
    tale("car_ice_cream", K::Accident, Abroad, ANYWHERE, Any, "the ice cream van",
        "A car of your embassy in {them} rolled down a hill without a driver and into an ice cream van. The seller lost a hand. The family wants a trial."),
    tale("car_crane", K::Accident, Abroad, ANYWHERE, Any, "the crane over the market",
        "Your embassy in {them} hired its own crane to save money. It fell on a market stall, and the diplomat at the controls had no licence. The seller is dead. The family wants a trial."),
    tale("car_stairs", K::Accident, Abroad, ANYWHERE, Any, "the waiter and the stairs",
        "At a dinner of your embassy in {them}, an attaché pushed a waiter, who fell down the stairs. Forty guests saw it, and none of them wants to be named. The family wants a trial."),
    tale("car_tram", K::Accident, Abroad, EUROPE, Any, "the empty tram",
        "After a farewell party, two of your diplomats in {them} took an empty tram for a ride. It did not stay empty of passengers, or on its rails. A student lost a foot. The family wants a trial."),
    tale("car_fireworks", K::Accident, Abroad, ASIA, Any, "the fireworks on the roof",
        "Fireworks from the roof of your embassy in {them} set a row of workshops alight. A tailor died looking for the cat. The family wants a trial."),
    // ---- Their diplomat here --------------------------------------------------------------
    tale("car_school", K::Accident, Home, ANYWHERE, Any, "the crossing guard",
        "A diplomat of {them} drove through a school crossing in your capital at twice the limit. A crossing guard is in hospital. The papers want a trial."),
    tale("car_nanny", K::Accident, Home, ANYWHERE, Any, "the unpaid nanny",
        "A nanny has escaped from the house of a diplomat of {them} after two years without pay or a day off. She has told your police everything. The papers want a trial."),
    tale("car_drunk_boat", K::Accident, Home, WEST, Any, "the stolen rowing boat",
        "A diplomat of {them} took a rowing boat from a park at midnight, and a night watchman drowned trying to stop it. The papers want a trial."),
    tale("car_ham", K::Accident, Home, ANYWHERE, Any, "eleven paintings and a ham",
        "Customs opened a diplomatic bag of {them} because it was dripping. Inside were eleven stolen paintings and a ham. The diplomat who carried it claims only the ham. The papers want a trial."),
    tale("car_parking", K::Accident, Home, EUROPE, Warm, "the blocked fire engine",
        "The embassy of {them} owes your capital for nine thousand parking tickets. Yesterday the car of one of its diplomats blocked a fire engine, and a house burned down. The papers want a trial."),
    tale("car_night_race", K::Accident, Home, ANYWHERE, Any, "the race at night",
        "Two young diplomats of {them} raced each other through your capital at night. A nurse on her way home did not see them in time. The papers want a trial."),
    tale("car_landlady", K::Accident, Home, ANYWHERE, Any, "the landlady",
        "A diplomat of {them} owed two years of rent. When the landlady came to ask for it, she was locked in the cellar for a night. She is seventy-eight. The papers want a trial."),
    tale("car_swan", K::Accident, Home, ANYWHERE, Any, "the boat race",
        "An attaché of {them} drove a motor boat through a rowing race in your capital. One of the rowers will not walk again. The attaché had bet on the other boat. The papers want a trial."),
    tale("car_crossbow", K::Accident, Home, ANYWHERE, Any, "the crossbow in the garden",
        "A diplomat of {them} was practising with a crossbow in the garden. The neighbour's gardener was behind the hedge, and is in hospital. The papers want a trial."),
    tale("car_builder", K::Accident, Home, ANYWHERE, Any, "the builder on the scaffold",
        "The embassy of {them} took down a scaffold that spoiled its view. A builder was still on it. The diplomat who gave the order has gone on leave. The papers want a trial."),
    tale("car_taxi", K::Accident, Home, ANYWHERE, Any, "the taxi driver's fare",
        "A diplomat of {them} did not like the price of a taxi and drove off in it. The driver was holding the door, and died in hospital. The papers want a trial."),
    tale("car_leopard", K::Accident, Home, AFRICA, Any, "the leopard in the flat",
        "The cultural attaché of {them} kept a leopard in a flat in your capital. It has met the postman, who lost an arm. The papers want a trial."),
    tale("car_horses", K::Accident, Home, LATIN, Any, "the riding school",
        "A diplomat of {them} came home late, by car, through the fence of a riding school. A girl and two horses were hurt. The diplomat asked who would pay for the car. The papers want a trial."),
    tale("car_well", K::Accident, Home, DRY_LANDS, Any, "the swimming pool upstairs",
        "A diplomat of {them} built a swimming pool on the third floor of a rented house. It is now on the ground floor, and so is the family from the second. The papers want a trial."),
    tale("car_golf", K::Accident, Home, EAST_ASIA, Any, "the golf ball",
        "A diplomat of {them} played golf from the embassy roof at night. A ball hit a cyclist on the bridge, who fell into the river and has not been found. The papers want a trial."),
    // ---- Microphones: ours found theirs ------------------------------------------------------
    tale("mic_walls", K::Microphones, Abroad, ANYWHERE, Any, "the microphones in the conference room",
        "Builders repairing your embassy in {them} have found microphones in the walls of the conference room."),
    tale("mic_plant", K::Microphones, Abroad, ANYWHERE, Any, "the plants that never needed water",
        "Somebody has noticed that three plants in your embassy in {them} never need water. There were microphones in the pots, and in the leaves."),
    tale("mic_gift", K::Microphones, Abroad, EURASIA, Any, "the cuckoo clock",
        "The carved clock that {them} gave your ambassador at New Year has stopped. The watchmaker found a microphone behind the cuckoo, and then looked at the other presents."),
    tale("mic_teapot", K::Microphones, Abroad, EAST_ASIA, Any, "the tea service",
        "Your ambassador in {them} was given a porcelain tea service by the foreign ministry. The cook dropped the pot. There was a microphone in it, and there is one in every cup."),
    tale("mic_air_conditioner", K::Microphones, Abroad, TROPICS, Any, "the air conditioning",
        "The air conditioning in your embassy in {them} has been repaired eight times this year. Your own engineer has now opened it. It was never broken: there is a microphone in every room."),
    tale("mic_neighbour", K::Microphones, Abroad, WEST, Warm, "the cable to the ministry next door",
        "Behind the bookshelves of your embassy in {them} are microphones, and their cable leads to the friendly ministry next door. Nobody expected it of them."),
    tale("mic_piano", K::Microphones, Abroad, ANYWHERE, Any, "the piano string",
        "The piano tuner of your embassy in {them} found a string that was not a string. It led to microphones in every room, and to a van that has driven off."),
    // ---- Microphones: they found ours -----------------------------------------------------------
    tale("mic_blamed", K::Microphones, Home, ANYWHERE, Any, "the microphones in their walls",
        "The embassy of {them} has found microphones in its walls and blames your government."),
    tale("mic_chandelier", K::Microphones, Home, ANYWHERE, Any, "the fallen chandelier",
        "The chandelier of the embassy of {them} fell during a dinner. Among the crystal the guests found six microphones, and the maker's label of a firm that works for your government."),
    tale("mic_carpets", K::Microphones, Home, ANYWHERE, Any, "the carpets",
        "The embassy of {them} had its carpets cleaned. Under them the cleaners found microphones, all with the property stamp of one of your ministries."),
    tale("mic_tree", K::Microphones, Home, ANYWHERE, Warm, "the humming tree",
        "Your city planted a tree in front of the embassy of {them}, as a sign of friendship. A gardener has now found out why it hummed."),
    // ---- Our citizen in their prison -------------------------------------------------------------
    tale("jail_photographer", K::Prisoner, Abroad, ANYWHERE, Any, "the photographer",
        "One of your citizens, a photographer, has been sentenced in {them} for pictures of a naval base. The photographer says they show a sunset. The case is widely reported at home."),
    tale("jail_teacher", K::Prisoner, Abroad, ANYWHERE, Any, "the teacher and the map",
        "A teacher from your country has been sentenced in {them} for a school map that draws a border in the wrong place. The map was printed in your capital. The case is widely reported at home."),
    tale("jail_driver", K::Prisoner, Abroad, ANYWHERE, Any, "the lorry driver",
        "A lorry driver from your country has been sentenced in {them} for twelve crates of rifles. The papers said that they were umbrellas, and the driver believed them. The case is widely reported at home."),
    tale("jail_climber", K::Prisoner, Abroad, ASIA, Any, "the climber",
        "One of your citizens climbed a mountain in {them} that is also a border. The sentence is for spying, and the case is widely reported at home."),
    tale("jail_nurse", K::Prisoner, Abroad, DRY_LANDS, Any, "the nurse",
        "A nurse from your country has been sentenced in {them} after a patient from a powerful family died. Two doctors say that nobody could have helped. The case is widely reported at home."),
    tale("jail_sailor", K::Prisoner, Abroad, SEAS, Any, "the sailor and the storm",
        "A storm drove one of your citizens and a small yacht into a closed port in {them}. The court did not believe in the storm. The case is widely reported at home."),
    tale("jail_student", K::Prisoner, Abroad, EURASIA, Any, "the student of rivers",
        "One of your students took soil samples in {them} for a thesis on rivers. A court has decided that rivers are secret. The case is widely reported at home."),
    tale("jail_shoes", K::Prisoner, Abroad, ANYWHERE, Cold, "the list of children's shoes",
        "An aid worker from your country has been sentenced in {them} for a list of names. The list was of children who needed shoes. The case is widely reported at home."),
    tale("jail_engineer", K::Prisoner, Abroad, ANYWHERE, Cold, "the engineer who warned of the bridge",
        "An engineer from your country has been sentenced in {them} because a bridge fell down. The engineer had written three letters to warn of it. The case is widely reported at home."),
    tale("jail_singer", K::Prisoner, Abroad, LATIN, Any, "one line of an anthem",
        "One of your singers changed a line of the national anthem of {them} on stage, and has been sentenced for it. The recording sells well, and the case is widely reported at home."),
    tale("jail_trader", K::Prisoner, Abroad, WEST, Any, "the trader and the policeman",
        "One of your traders has been sentenced in {them} for selling machine parts to the wrong customer. The customer was a policeman. The case is widely reported at home."),
    // ---- Their citizen in ours ---------------------------------------------------------------------
    tale("jail_visitor", K::Prisoner, Home, ANYWHERE, Any, "the collector of lighthouses",
        "A visitor from {them} has been sentenced for photographs of one of your naval bases. The visitor collects pictures of lighthouses. Their government asks for mercy."),
    tale("jail_hacker", K::Prisoner, Home, ANYWHERE, Any, "the exchange student",
        "A seventeen-year-old from {them} got into the computers of your ministry of defence during a school exchange, and has been sentenced. Their government asks for mercy."),
    tale("jail_balloon", K::Prisoner, Home, ANYWHERE, Any, "the balloonist",
        "An amateur balloonist from {them} drifted over one of your missile ranges, took pictures of the sunrise and has been sentenced for it. Their government asks for mercy."),
    tale("jail_captain", K::Prisoner, Home, ANYWHERE, Any, "the captain and the anchor",
        "The captain of a freighter from {them} has been sentenced for cutting one of your sea cables with an anchor. The captain swears that it was not on the chart. Their government asks for mercy."),
    tale("jail_smuggler", K::Prisoner, Home, TROPICS, Any, "the grandmother's parcel",
        "A grandmother from {them} has been sentenced at your airport for carrying a neighbour's parcel. She had not asked what was in it. Their government asks for mercy."),
    tale("jail_protester", K::Prisoner, Home, WEST, Any, "the rude banner",
        "A student from {them} has been sentenced for climbing the fence of one of your power stations with a banner. The banner was rude. Their government asks for mercy."),
    tale("jail_beekeeper", K::Prisoner, Home, ANYWHERE, Any, "the beekeeper",
        "A beekeeper from {them} has been sentenced for bringing in forty queens in a hat box. The bees carried a disease, and half of the hives in one county are dead. Their government asks for mercy."),
    tale("jail_painter", K::Prisoner, Home, ANYWHERE, Any, "the painter of banknotes",
        "A painter from {them} has been sentenced for paying hotel bills with drawings of your banknotes. The hotels kept the drawings, and one has sold for more than the bill. Their government asks for mercy."),
    tale("jail_footballer", K::Prisoner, Home, ANYWHERE, Any, "the footballer",
        "A young footballer from {them} has been sentenced for a brawl outside a night club, a week before the biggest match of the season. The other man lost an eye. Their government asks for mercy."),
    tale("jail_stowaway", K::Prisoner, Home, AFRICA, Any, "the stowaway",
        "A stowaway from {them} opened the wrong door of an aircraft over your capital and has been sentenced for it. Two hundred people landed safely. Their government asks for mercy."),
    tale("jail_diver", K::Prisoner, Home, SEAS, Any, "the diver and the wreck",
        "A diver from {them} has been sentenced for lifting a bell from one of your warships, which sank with all hands long ago. The diver says that it was for a church. Their government asks for mercy."),
    tale("jail_chess", K::Prisoner, Home, EURASIA, Any, "the chess player",
        "A chess player from {them} has been sentenced for carrying letters to a spy in a chess clock. The player lost every game of the tournament. Their government asks for mercy."),
    // ---- A quiet word ----------------------------------------------------------------------------------
    tale("word_deputy", K::QuietWord, Abroad, ANYWHERE, Cold, "a word in private",
        "A deputy minister of {them} has told your ambassador in private that better relations would serve both countries."),
    tale("word_chess", K::QuietWord, Abroad, EURASIA, Cold, "a game of chess",
        "Your ambassador plays chess with a general of {them} every other Sunday. This time the general let the clock run out, and said that better relations would serve both countries."),
    tale("word_clinic", K::QuietWord, Abroad, ANYWHERE, Cold, "a dentist's waiting room",
        "The foreign minister of {them} met your ambassador in the waiting room of a dentist, which was no accident. Better relations, said the minister, would serve both countries."),
    tale("word_tea", K::QuietWord, Abroad, ASIA, Cold, "the third cup of tea",
        "Your ambassador in {them} was asked to tea by a retired leader who retires very little. After the third cup came the message: better relations would serve both countries."),
    tale("word_ambassador", K::QuietWord, Home, ANYWHERE, Cold, "a word in private",
        "The ambassador of {them} says in private that better relations would serve both countries."),
    tale("word_garden", K::QuietWord, Home, ANYWHERE, Cold, "two walks around a pond",
        "At a garden party the ambassador of {them} walked twice around the pond with your foreign minister. The message was short: better relations would serve both countries."),
    tale("word_letter", K::QuietWord, Home, ANYWHERE, Cold, "a letter without a stamp",
        "A letter from the leader of {them} has arrived without a stamp, a date or an official seal. It says that better relations would serve both countries."),
];

/// Years before the same version can be told again.
pub const TALE_YEARS: u32 = 12;

pub(super) fn find_tale(id: &str) -> Option<&'static Tale> {
    TALES.iter().find(|t| t.id == id)
}
/// What is said when no version is recorded.
pub(super) fn plain_tale(kind: TroubleKind, side: Side) -> &'static str {
    match (kind, side) {
        (K::Spies, Abroad) => {
            "{them} has arrested another member of your embassy staff for spying."
        }
        (K::Spies, Home) => {
            "Your security service has caught another member of the embassy staff of {them} spying."
        }
        _ => TALES
            .iter()
            .find(|t| t.kind == kind && t.side == side && t.places.is_empty())
            .map_or("", |t| t.text),
    }
}
/// The part of the world a power belongs to, in the terms of the smaller states.
fn part_of_world(content: &Content, code: &str) -> String {
    let base = match code {
        "GBR" | "FRA" | "DEU" => "europe",
        "RUS" => "eurasia",
        "USA" => "north_america",
        "CHN" | "JPN" | "PRK" => "east_asia",
        "IND" => "south_asia",
        "MMR" => "southeast_asia",
        "SAU" | "IRN" => "middle_east",
        "ZAF" => "africa",
        "BRA" => "latin_america",
        "CUB" => "caribbean",
        _ => crate::strategy::roster::home_region(code),
    };
    if !base.is_empty() {
        return base.into();
    }
    let rules = content.strategy.as_ref();
    (rules.and_then(|r| r.minor(code))).map_or(String::new(), |m| m.region.clone())
}
impl World {
    /// The versions that fit these two countries and were not told in recent years.
    pub(super) fn fresh_tales(
        &self,
        content: &Content,
        kind: TroubleKind,
        owner: &CountryId,
        host: &CountryId,
    ) -> Vec<&'static Tale> {
        let me = &self.player;
        let (side, them) = if owner == me {
            (Abroad, host)
        } else {
            (Home, owner)
        };
        let region = part_of_world(content, &them.0);
        let opinion = self.st().opinion(me, them);
        let today = self.day.units();
        let told = |t: &Tale| {
            (self.em().told.get(t.id)).is_some_and(|d| d.units() + TALE_YEARS * 365 > today)
        };
        TALES
            .iter()
            .filter(|t| t.kind == kind && t.side == side)
            .filter(|t| t.places.is_empty() || t.places.contains(&region.as_str()))
            .filter(|t| t.mood.fits(opinion) && !told(t))
            .collect()
    }
    /// One fresh version. Those written for this part of the world or this relationship
    /// come up more often than those that could happen anywhere.
    pub(super) fn pick_tale(
        &self,
        content: &Content,
        kind: TroubleKind,
        owner: &CountryId,
        host: &CountryId,
        id: u64,
    ) -> Option<String> {
        let fresh = self.fresh_tales(content, kind, owner, host);
        let weight =
            |t: &Tale| 1 + 2 * i32::from(!t.places.is_empty()) + i32::from(t.mood != Mood::Any);
        let total: i32 = fresh.iter().map(|t| weight(t)).sum();
        if total == 0 {
            return None;
        }
        let mut pick = self.roll(&format!("embassy:tale:{id}"), total);
        for t in fresh {
            pick -= weight(t);
            if pick < 0 {
                return Some(t.id.into());
            }
        }
        None
    }
}
#[cfg(test)]
mod tests;
