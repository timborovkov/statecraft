//! Who and what a storyline is about in one country.
//!
//! The storylines themselves name no country. They speak of a friend, a neighbour, a town
//! or a works, and this module finds them in the campaign as it stands on the day the
//! story begins. The choice is saved, so the last chapter is about the same town as the
//! first one, and it is drawn by lot among those that fit, so that two campaigns of one
//! country differ.
use super::super::views::name;
use super::*;

/// A stronger country on good terms with this one.
pub(super) const FRIEND: &str = "friend";
/// Another strong country, which watches the friendship.
pub(super) const OTHER: &str = "other";
/// A country this one gets on badly with.
pub(super) const RIVAL: &str = "rival";
/// A country across the border.
pub(super) const NEAR: &str = "near";

/// What a storyline needs before it can begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Friend,
    Other,
    Rival,
    Near,
    /// A town that is not the capital.
    Town,
    Port,
    /// An industry that employs a town.
    Works,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct StoryCast {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friend: Option<CountryId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<CountryId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rival: Option<CountryId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub near: Option<CountryId>,
    /// Province and place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub town: Option<(String, CityKind)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<(String, CityKind)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub works: Option<Good>,
}
impl StoryCast {
    fn country(&self, part: &str) -> Option<&CountryId> {
        match part {
            FRIEND => self.friend.as_ref(),
            OTHER => self.other.as_ref(),
            RIVAL => self.rival.as_ref(),
            NEAR => self.near.as_ref(),
            _ => None,
        }
    }
    /// Whether everybody and everything it names is part of this campaign.
    pub(super) fn known(&self, world: &World) -> bool {
        let who = [&self.friend, &self.other, &self.rival, &self.near];
        let places = [&self.town, &self.port];
        (who.into_iter().flatten()).all(|c| world.countries.contains_key(c))
            && (places.into_iter().flatten()).all(|(p, k)| city_profile(p, *k).is_some())
    }
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}
/// The place where a good is made, as the people who work there call it.
fn works_name(good: Good) -> &'static str {
    match good {
        Good::Oil => "refinery",
        Good::Gas => "gas plant",
        Good::Coal => "coal mine",
        Good::Metals => "smelter",
        Good::Grain => "cannery",
        Good::Chemicals => "fertiliser plant",
        Good::Steel => "steelworks",
        Good::Machinery => "machine works",
        Good::Vehicles => "vehicle plant",
        Good::Electronics => "radio factory",
        Good::Pharma => "medicine plant",
        Good::Consumer => "textile mill",
        Good::Services => "telephone exchange",
        Good::Arms => "arsenal",
    }
}
/// The people whose support a government cannot do without.
fn circle_name(rule: Rule) -> &'static str {
    match rule {
        VOTE => "the governing party",
        PARTY => "the party leadership",
        CROWN => "the royal family",
        CLERGY => "the senior clergy",
        JUNTA => "the council of officers",
        _ => "your inner circle",
    }
}
/// The largest first; of the best few, one by lot.
fn pick<T>(world: &World, key: &str, most: usize, mut list: Vec<(i64, T)>) -> Option<T> {
    list.sort_by_key(|(v, _)| std::cmp::Reverse(*v));
    list.truncate(most);
    if list.is_empty() {
        return None;
    }
    let at = world.roll(key, list.len() as i32) as usize;
    Some(list.swap_remove(at).1)
}

impl Chain {
    /// The countries that its answers name by their code.
    pub(super) fn named(&self) -> impl Iterator<Item = &'static str> {
        let answers = self.steps.iter().flat_map(|s| s.choices);
        let effects = answers.flat_map(|c| {
            let odds = c.gamble.iter().flat_map(|g| g.good.iter().chain(g.bad));
            c.sure.iter().chain(odds)
        });
        effects.filter_map(|f| match f {
            Fx::With(who, _) | Fx::Trust(who, _)
                if !["all", FRIEND, OTHER, RIVAL, NEAR].contains(who) =>
            {
                Some(*who)
            }
            _ => None,
        })
    }
}
/// Stands before a word that was just filled in.
const MARK: char = '\u{1}';
/// Gives a word that was filled in a capital where it opens a sentence.
fn sentence_case(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut parts = text.split(MARK);
    out.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let before = out.trim_end();
        let mut letters = part.chars();
        match letters.next() {
            Some(first) if before.is_empty() || before.ends_with(['.', '?', '!']) => {
                out.extend(first.to_uppercase());
                out.push_str(letters.as_str());
            }
            _ => out.push_str(part),
        }
    }
    out
}

impl World {
    /// Whether every country the story names is part of this campaign. A smaller world
    /// does not have them all.
    pub(super) fn has_everybody(&self, chain: &Chain) -> bool {
        (chain.named()).all(|c| self.countries.contains_key(&CountryId(c.into())))
    }
    /// Finds everything a storyline speaks of, or nothing if this country lacks a part.
    pub(super) fn story_cast(
        &self,
        content: &Content,
        id: &CountryId,
        chain: &Chain,
    ) -> Option<StoryCast> {
        let mut cast = StoryCast::default();
        for part in chain.needs {
            let key = format!("story:cast:{}:{}:{part:?}", chain.id, id.0);
            match part {
                Part::Friend => cast.friend = Some(self.cast_friend(content, id)?),
                Part::Other => {
                    let list = self.cast_powers(content, id, |c| Some(c) != cast.friend.as_ref());
                    cast.other = Some(pick(self, &key, 2, list)?);
                }
                Part::Rival => cast.rival = Some(self.cast_rival(content, id)?),
                Part::Near => {
                    let rules = content.strategy.as_ref()?;
                    let list = (rules.nation(id)?.neighbours.iter())
                        .filter(|c| self.cast_open(id, c))
                        .filter(|c| {
                            ![&cast.rival, &cast.friend]
                                .iter()
                                .any(|o| o.as_ref() == Some(*c))
                        })
                        .map(|c| (self.scale(content, c), c.clone()));
                    cast.near = Some(pick(self, &key, 3, list.collect())?);
                }
                Part::Works => {
                    let made = &self.st().industry.nations[id].levels;
                    let list = (Good::ALL.iter())
                        // Offices are everywhere, and no town lives from them.
                        .filter(|g| **g != Good::Services && made[g.index()] > 0)
                        .map(|g| (i64::from(made[g.index()] * g.info().size), *g));
                    cast.works = Some(pick(self, &key, 3, list.collect())?);
                }
                Part::Town | Part::Port => {
                    let port = *part == Part::Port;
                    let capital = &content.country(id)?.capital;
                    let at_work = cast.works;
                    let list = (self.st().provinces_of(&id.0))
                        .filter_map(|(p, _)| Some((p, city_group(p)?)))
                        .flat_map(|(p, group)| {
                            let home = at_work.map(|good| group.home_of(good));
                            (group.hubs.iter())
                                .filter(move |h| (h.kind == CityKind::Port) == port || !port)
                                .filter(|h| port || &h.name != capital)
                                .map(move |h| {
                                    // Work comes to the town that is known for it.
                                    let fits = i64::from(home == Some(h.kind)) + 1;
                                    (i64::from(h.people) * fits, (p.to_string(), h.kind))
                                })
                        });
                    let place = Some(pick(self, &key, 5, list.collect())?);
                    if port {
                        cast.port = place;
                    } else {
                        cast.town = place;
                    }
                }
            }
        }
        Some(cast)
    }
    /// Whether two governments are on speaking terms.
    fn cast_open(&self, id: &CountryId, c: &CountryId) -> bool {
        c != id
            && self.countries.contains_key(c)
            && !self.st().wars_of(id).any(|w| w.side(c).is_some())
    }
    /// Countries that count for more than this one, by weight and goodwill.
    fn cast_powers(
        &self,
        content: &Content,
        id: &CountryId,
        fits: impl Fn(&CountryId) -> bool,
    ) -> Vec<(i64, CountryId)> {
        let own = self.scale(content, id);
        (self.countries.keys())
            .filter(|c| self.cast_open(id, c) && fits(c))
            .filter_map(|c| {
                let opinion = i64::from(self.st().opinion(id, c));
                let size = self.scale(content, c);
                // Twice the economy at least, since the scale is a root.
                let weight = i64::from((size.max(1)).ilog2()) * 12;
                (opinion > -15 && size * 10 >= own * 14).then(|| (opinion + weight, c.clone()))
            })
            .collect()
    }
    fn cast_friend(&self, content: &Content, id: &CountryId) -> Option<CountryId> {
        let ally = |c: &CountryId| self.st().has_pact(id, c, Pact::Alliance);
        let list = self.cast_powers(content, id, |c| ally(c) || self.st().opinion(id, c) >= 5);
        let best = |(v, c): &(i64, CountryId)| (v + 40 * i64::from(ally(c)), c.clone());
        list.into_iter().max_by_key(best).map(|(_, c)| c)
    }
    /// The neighbour with whom relations are worst.
    fn cast_rival(&self, content: &Content, id: &CountryId) -> Option<CountryId> {
        (content.strategy.as_ref()?.nation(id)?.neighbours.iter())
            .filter(|c| self.cast_open(id, c) && self.st().opinion(id, c) <= -10)
            .min_by_key(|c| {
                let weight = i64::from(self.scale(content, c).max(1).ilog2()) * 3;
                i64::from(self.st().opinion(id, c)) - weight
            })
            .cloned()
    }
    /// The country a consequence means. Parts are looked up in the storyline this
    /// government is living through; there is never more than one.
    pub(super) fn story_who(&self, id: &CountryId, code: &'static str) -> Option<&'static str> {
        if !matches!(code, FRIEND | OTHER | RIVAL | NEAR) {
            return Some(code);
        }
        let who = self.storyline_of(id)?.cast.as_ref()?.country(code)?;
        self.countries.contains_key(who).then_some(())?;
        Some(focus::focus_plan(who)?.tree.country)
    }
    /// Fills in the names. A story that was told before it had a cast reads in general words.
    pub(super) fn cast_words(
        &self,
        content: &Content,
        id: &CountryId,
        cast: Option<&StoryCast>,
        text: &str,
    ) -> String {
        if !text.contains('{') {
            return with_articles(text);
        }
        let none = StoryCast::default();
        let cast = cast.unwrap_or(&none);
        let who = |part: &str, else_: &str| {
            cast.country(part)
                .map_or_else(|| else_.to_string(), |c| name(content, c))
        };
        let place = |at: &Option<(String, CityKind)>, else_: &str| {
            at.as_ref().map_or_else(
                || else_.to_string(),
                |(p, kind)| self.city_name(p, *kind).to_string(),
            )
        };
        let p = self.polity_of(id);
        let house = (p.chambers.iter())
            .find(|c| c.kind == ChamberKind::Lower)
            .or(p.chambers.first())
            .map_or_else(|| "parliament".into(), |c| format!("the {}", c.name));
        let works = cast.works;
        let words = [
            ("{country}", name(content, id)),
            (
                "{capital}",
                content
                    .country(id)
                    .map_or_else(String::new, |c| c.capital.clone()),
            ),
            ("{friend}", who(FRIEND, "your ally")),
            ("{other}", who(OTHER, "another power")),
            ("{rival}", who(RIVAL, "your rival")),
            ("{near}", who(NEAR, "your neighbour")),
            ("{town}", place(&cast.town, "the town")),
            ("{port}", place(&cast.port, "the port")),
            ("{works}", works.map_or("works", works_name).into()),
            (
                "{goods}",
                works.map_or_else(|| "goods".into(), |g| g.lower()),
            ),
            ("{house}", house),
            ("{circle}", circle_name(rule_of(&p.regime)).into()),
        ];
        let mut out = text.to_string();
        for (key, word) in words {
            if out.contains(key) {
                out = sentence_case(&out.replace(key, &format!("{MARK}{word}")));
            }
        }
        with_articles(&out)
    }
}
impl StoryRun {
    pub(super) fn cast_as(&mut self, cast: StoryCast) {
        self.cast = (!cast.is_empty()).then_some(cast);
    }
}

#[test]
fn a_filled_in_word_opens_a_sentence_with_a_capital() {
    let text =
        format!("{MARK}the party asks. {MARK}the party and {MARK}the town wait? {MARK}iron.");
    let expected = "The party asks. The party and the town wait? Iron.";
    assert_eq!(sentence_case(&text), expected);
}
