//! Parts of a national plan that come and go with the country: how a plan is put together from
//! them, and how one part takes the place of another during a campaign.
//!
//! A country without parts keeps the one authored tree of `focus_plan`. A country with parts
//! remembers their names in its record, together with the names of its own provinces,
//! neighbours and goods. The same record always gives the same plan, so a save needs no more.
use super::*;
use std::sync::{Mutex, OnceLock};

simple_enum!(
    /// What a part of the plan answers. A country has one of each, and can live on two things.
    FocusSlot {
        Situation => "Situation",
        Region => "Region",
        Living => "What it lives on",
        Government => "Government",
        People => "Its people",
        Trouble => "Trouble",
    }
);
/// A part of a plan that several countries can share.
#[derive(Clone, Copy, Debug)]
pub struct FocusModule {
    pub key: &'static str,
    pub slot: FocusSlot,
    pub name: &'static str,
    pub focuses: &'static [NationalFocus],
    pub spirits: &'static [FocusSpirit],
    pub letters: &'static [FocusLetter],
}
/// Focuses that exist only where two parts meet.
#[derive(Clone, Copy, Debug)]
pub struct FocusCrossing {
    pub of: [&'static str; 2],
    pub focuses: &'static [NationalFocus],
}
/// What a word stands for, which decides what may be written there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusWord {
    /// Text for people.
    Name,
    /// Code of another country.
    Country,
    /// Key of a part of the world.
    Region,
    /// Id of a kind of building.
    Building,
    /// Id of one good.
    Good,
    /// A number that a mission asks for, set from the figures of the country: `{ore_goal}` in a
    /// text and `Sells("@ore", GOAL)` as its condition.
    Goal,
}
/// In a condition of a part: the number that the country has set itself, a word of its plan.
pub(super) const GOAL: i64 = i64::MIN;
/// The words that a country lends to its plan: `{near}` in a text, `@near` in a reward.
pub const FOCUS_WORDS: [(&str, FocusWord); 32] = [
    ("land", FocusWord::Name),
    ("capital", FocusWord::Name),
    ("second", FocusWord::Name),
    ("poorest", FocusWord::Name),
    ("restive", FocusWord::Name),
    ("coast", FocusWord::Name),
    ("near", FocusWord::Country),
    ("near_name", FocusWord::Name),
    ("next", FocusWord::Country),
    ("next_name", FocusWord::Name),
    ("region", FocusWord::Region),
    ("region_name", FocusWord::Name),
    ("mine", FocusWord::Building),
    ("ore", FocusWord::Good),
    ("ore_name", FocusWord::Name),
    ("estate", FocusWord::Building),
    ("crop", FocusWord::Good),
    ("crop_name", FocusWord::Name),
    ("maker", FocusWord::Building),
    ("ore_goal", FocusWord::Goal),
    ("fuel_goal", FocusWord::Goal),
    ("meat_goal", FocusWord::Goal),
    ("machine_tools_goal", FocusWord::Goal),
    ("fuel_home_goal", FocusWord::Goal),
    ("meat_home_goal", FocusWord::Goal),
    ("machine_tools_home_goal", FocusWord::Goal),
    ("mine_goal", FocusWord::Goal),
    ("debt_goal", FocusWord::Goal),
    ("thaw_goal", FocusWord::Goal),
    ("idle_goal", FocusWord::Goal),
    ("fields_goal", FocusWord::Goal),
    ("taught_goal", FocusWord::Goal),
];
/// Longest name that a plan takes in.
const WORD_MOST: usize = 60;

/// The plan as last put together. It follows from the rest of the brief, so it is neither
/// saved nor compared.
#[derive(Clone, Debug, Default)]
struct Built(OnceLock<&'static FocusPlan>);
impl PartialEq for Built {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Built {}

/// Which parts the plan of a country has today, and the names that fill them.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FocusBrief {
    /// Keys of the parts, in the order of [`FocusSlot`].
    modules: Vec<String>,
    words: BTreeMap<String, String>,
    /// Parts that a plan written for this one country makes needless: what it tells itself.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    told: Vec<String>,
    /// Parts that were exchanged but left something behind.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    gone: Vec<String>,
    /// Focuses of those parts that were finished or begun.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    past: BTreeSet<String>,
    /// Missions that were fulfilled when their part came, and what they ask for instead.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    further: BTreeMap<String, i64>,
    #[serde(skip)]
    built: Built,
}
impl FocusBrief {
    pub fn new(modules: Vec<String>, words: BTreeMap<String, String>) -> Self {
        let mut modules = modules;
        modules.sort_by_key(|k| focus_module(k).map(|m| m.slot));
        Self {
            modules,
            words,
            ..Self::default()
        }
    }
    /// A brief without parts, for a plan that already tells of these.
    pub(super) fn written(told: Vec<&'static str>, words: BTreeMap<String, String>) -> Self {
        Self {
            words,
            told: told.into_iter().map(String::from).collect(),
            ..Self::default()
        }
    }
    pub(super) fn set_modules(&mut self, keys: &[&'static str]) {
        self.modules = keys.iter().map(|k| (*k).to_string()).collect();
        self.modules
            .sort_by_key(|k| focus_module(k).map(|m| m.slot));
        self.built = Built::default();
    }
    pub fn told(&self) -> impl Iterator<Item = &'static str> {
        self.told
            .iter()
            .filter_map(|k| focus_module(k))
            .map(|m| m.key)
    }
    pub fn modules(&self) -> impl Iterator<Item = &'static FocusModule> {
        self.modules.iter().filter_map(|k| focus_module(k))
    }
    /// Parts of earlier days whose finished work still counts.
    pub fn earlier(&self) -> impl Iterator<Item = &'static FocusModule> {
        self.gone.iter().filter_map(|k| focus_module(k))
    }
    pub fn module(&self, slot: FocusSlot) -> Option<&'static FocusModule> {
        self.modules().find(|m| m.slot == slot)
    }
    pub fn word(&self, key: &str) -> Option<&str> {
        self.words.get(key).map(String::as_str)
    }
    fn missions(&self) -> impl Iterator<Item = (&'static FocusModule, &'static NationalFocus)> {
        self.modules()
            .flat_map(|m| m.focuses.iter().map(move |f| (m, f)))
            .filter(|(_, f)| f.is_mission())
    }
    /// The plan these parts make for a country.
    pub(super) fn plan(&self, id: &CountryId) -> &'static FocusPlan {
        self.built.0.get_or_init(|| {
            let bare = self.modules.is_empty() && self.gone.is_empty() && self.past.is_empty();
            // The plan of a country with a tree of its own, as it was written.
            match focus_plan(id).filter(|_| bare) {
                Some(plan) => plan,
                None => interned(id, self),
            }
        })
    }
    /// Whether every part, name and code can be used by this country.
    pub(super) fn sound(&self, content: &Content, id: &CountryId) -> bool {
        let Some(rules) = content.strategy.as_ref() else {
            return false;
        };
        let country = |c: &str| {
            c != id.0 && (content.countries.iter().any(|x| x.id.0 == c) || rules.minor(c).is_some())
        };
        let slots: BTreeSet<_> = self.modules().map(|m| m.slot).collect();
        let known = |k: &String| focus_module(k).is_some();
        let old = self.earlier().flat_map(|m| m.focuses);
        let old = old.chain(crossings().iter().flat_map(|c| c.focuses));
        let old: BTreeSet<&str> = old.map(|f| f.id).collect();
        base_tree(id).is_some()
            && self
                .modules
                .iter()
                .chain(&self.gone)
                .chain(&self.told)
                .all(known)
            && self.modules.iter().collect::<BTreeSet<_>>().len() == self.modules.len()
            && slots.iter().all(|s| {
                let most = 1 + usize::from(*s == FocusSlot::Living);
                self.modules().filter(|m| m.slot == *s).count() <= most
            })
            && self.gone.iter().all(|k| !self.modules.contains(k))
            && self.gone.iter().collect::<BTreeSet<_>>().len() == self.gone.len()
            && self.past.iter().all(|f| old.contains(f.as_str()))
            && self
                .further
                .iter()
                .all(|(k, n)| (-100..=999).contains(n) && self.missions().any(|(_, f)| f.id == k))
            && self.words.len() == FOCUS_WORDS.len()
            && FOCUS_WORDS.iter().all(|(key, kind)| {
                self.words.get(*key).is_some_and(|w| match kind {
                    FocusWord::Name => {
                        !w.trim().is_empty()
                            && w.chars().count() <= WORD_MOST
                            && !w.contains(['{', '}', '@'])
                    }
                    FocusWord::Country => country(w),
                    FocusWord::Region => rules.regions.contains_key(w),
                    FocusWord::Building => eco_table().kind(w).is_some(),
                    FocusWord::Good => eco_table().good(w).is_some(),
                    FocusWord::Goal => w.parse().is_ok_and(|n: i64| (-100..=99_999).contains(&n)),
                })
            })
    }
}

/// Every part there is.
fn modules() -> &'static BTreeMap<&'static str, &'static FocusModule> {
    static ALL: OnceLock<BTreeMap<&'static str, &'static FocusModule>> = OnceLock::new();
    ALL.get_or_init(|| {
        let list = trees::MODULES.into_iter().flatten();
        #[cfg(test)]
        let list = list.chain(super::trial::MODULES);
        list.map(|m| (m.key, m)).collect()
    })
}
pub fn focus_modules() -> impl Iterator<Item = &'static FocusModule> {
    modules().values().copied()
}
pub fn focus_module(key: &str) -> Option<&'static FocusModule> {
    modules().get(key).copied()
}
fn crossings() -> &'static [FocusCrossing] {
    static ALL: OnceLock<Vec<FocusCrossing>> = OnceLock::new();
    ALL.get_or_init(|| {
        let list = trees::CROSSINGS.iter();
        #[cfg(test)]
        let list = list.chain(super::trial::CROSSINGS);
        list.copied().collect()
    })
}
/// The part of the plan that no change of the country touches: the tree written for it, or
/// what every plan of parts shares.
fn base_tree(id: &CountryId) -> Option<&'static FocusTree> {
    let written = focus_trees().iter().find(|t| t.country == id.0);
    written.or_else(|| trees::base_tree(id))
}

// ---- Words -------------------------------------------------------------------------

/// Fills the names of a country into what several countries share. What needs nothing filled in
/// is handed on as it is.
struct Fill<'a>(&'a BTreeMap<String, String>);
fn capital(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}
fn keep<T>(list: Vec<T>) -> &'static [T] {
    Vec::leak(list)
}
impl Fill<'_> {
    fn text(&self, text: &'static str) -> &'static str {
        self.filled(text, str::to_string)
    }
    /// The name of a focus is a title: "The Cotton Board", though the crop is "cotton".
    fn title(&self, text: &'static str) -> &'static str {
        self.filled(text, |word| {
            let words = word.split(' ').map(|w| match w {
                "and" | "of" | "the" => w.to_string(),
                _ => capital(w),
            });
            words.collect::<Vec<_>>().join(" ")
        })
    }
    fn filled(&self, text: &'static str, word: impl Fn(&str) -> String) -> &'static str {
        if !text.contains('{') {
            return text;
        }
        let mut out = String::with_capacity(text.len() + 24);
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('{') {
            out.push_str(before);
            let (key, after) = after.split_once('}').unwrap_or((after, ""));
            out.push_str(&word(self.0.get(key).map_or(key, String::as_str)));
            rest = after;
        }
        out.push_str(rest);
        // A name can open a sentence.
        String::leak(capital(&out))
    }
    fn code(&self, code: &'static str) -> &'static str {
        match code.strip_prefix('@') {
            Some(key) => String::leak(self.0.get(key).cloned().unwrap_or_default()),
            None => code,
        }
    }
    /// What the country has set itself, see `FocusWord::Goal`.
    fn goal(&self, what: &str) -> i64 {
        let key = format!("{}_goal", what.trim_start_matches('@'));
        let goal = self.0.get(&key).and_then(|n| n.parse().ok());
        goal.expect("a word for every goal")
    }
    fn condition(&self, c: &FocusCondition) -> FocusCondition {
        use FocusCondition as C;
        match *c {
            C::Ally(p) => C::Ally(self.code(p)),
            C::TradePartner(p) => C::TradePartner(self.code(p)),
            C::Friend(p, GOAL) => C::Friend(self.code(p), self.goal("thaw")),
            C::Friend(p, n) => C::Friend(self.code(p), n),
            C::Cold(p, n) => C::Cold(self.code(p), n),
            C::Embassy(p) => C::Embassy(self.code(p)),
            C::Region(r, n) => C::Region(self.code(r), n),
            C::State(p) => C::State(self.code(p)),
            C::Foothold(p, n) => C::Foothold(self.code(p), n),
            C::DebtBelow(GOAL) => C::DebtBelow(self.goal("debt")),
            C::Makes(g, GOAL) => C::Makes(self.code(g), self.goal(&format!("{g}_home"))),
            C::Makes(g, n) => C::Makes(self.code(g), n),
            C::Sells(g, GOAL) => C::Sells(self.code(g), self.goal(g)),
            C::Folk(what, GOAL) => C::Folk(what, self.goal(what.key())),
            C::FolkBelow(what, GOAL) => C::FolkBelow(what, self.goal(what.key())),
            C::Sells(g, n) => C::Sells(self.code(g), n),
            C::Buys(g, n) => C::Buys(self.code(g), n),
            C::Runs(k, GOAL) => C::Runs(self.code(k), self.goal(k)),
            C::Runs(k, n) => C::Runs(self.code(k), n),
            C::Any(list) => C::Any(self.conditions(list)),
            other => other,
        }
    }
    fn conditions(&self, list: &'static [FocusCondition]) -> &'static [FocusCondition] {
        let new: Vec<_> = list.iter().map(|c| self.condition(c)).collect();
        if new == list { list } else { keep(new) }
    }
    fn reward(&self, r: &FocusReward) -> FocusReward {
        use FocusReward as R;
        match *r {
            R::Toward(p, v) => R::Toward(self.code(p), v),
            R::Region(p, v) => R::Region(self.code(p), v),
            R::Foothold(p, v) => R::Foothold(self.code(p), v),
            R::Claim(p) => R::Claim(self.code(p)),
            R::Offer(p, pact) => R::Offer(self.code(p), pact),
            R::Treaty(p, a, b) => R::Treaty(self.code(p), a, b),
            R::Embassy(p) => R::Embassy(self.code(p)),
            R::Rivalry(p) => R::Rivalry(self.code(p)),
            R::Site(k, at, size) => R::Site(self.code(k), at, size),
            R::Method(k, way) => R::Method(self.code(k), way),
            R::Duty(g, come, leave) => R::Duty(self.code(g), come, leave),
            R::Reserve(g, days) => R::Reserve(self.code(g), days),
            R::Investors(k, share) => R::Investors(self.code(k), share),
            other => other,
        }
    }
    fn rewards(&self, list: &'static [FocusReward]) -> &'static [FocusReward] {
        let new: Vec<_> = list.iter().map(|r| self.reward(r)).collect();
        if new == list { list } else { keep(new) }
    }
    fn focus(&self, f: &NationalFocus) -> NationalFocus {
        NationalFocus {
            name: self.title(f.name),
            text: self.text(f.text),
            open: self.conditions(f.open),
            needs: self.conditions(f.needs),
            gives: self.rewards(f.gives),
            more: self.rewards(f.more),
            ..*f
        }
    }
    fn spirit(&self, s: &FocusSpirit) -> FocusSpirit {
        FocusSpirit {
            name: self.title(s.name),
            text: self.text(s.text),
            end: match s.end {
                FocusSpiritEnd::While(c) => FocusSpiritEnd::While(self.condition(&c)),
                other => other,
            },
            ..*s
        }
    }
    fn letter(&self, l: &FocusLetter) -> FocusLetter {
        let answers = l.answers.iter();
        FocusLetter {
            title: self.text(l.title),
            text: self.text(l.text),
            answers: keep(
                answers
                    .map(|(label, list)| (self.text(label), self.rewards(list)))
                    .collect(),
            ),
            ..*l
        }
    }
}

// ---- Putting a plan together ---------------------------------------------------------

/// One plan for every different brief, however often a campaign is loaded or copied.
fn interned(id: &CountryId, brief: &FocusBrief) -> &'static FocusPlan {
    type Known = BTreeMap<String, &'static FocusPlan>;
    static KNOWN: Mutex<Known> = Mutex::new(BTreeMap::new());
    let key = format!(
        "{}|{:?}|{:?}|{:?}|{:?}|{:?}",
        id.0, brief.modules, brief.gone, brief.past, brief.words, brief.further
    );
    let mut known = KNOWN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    known
        .entry(key)
        .or_insert_with(|| Box::leak(Box::new(compose(id, brief))))
}
fn compose(id: &CountryId, brief: &FocusBrief) -> FocusPlan {
    let base = base_tree(id).expect("a checked brief");
    let fill = Fill(&brief.words);
    let mut homes: BTreeMap<&'static str, &'static FocusModule> = BTreeMap::new();
    let mut own: Vec<NationalFocus> = base.own.iter().map(|f| fill.focus(f)).collect();
    let mut spirits: Vec<FocusSpirit> = base.spirits.iter().map(|s| fill.spirit(s)).collect();
    let mut letters: Vec<FocusLetter> = base.letters.iter().map(|l| fill.letter(l)).collect();
    for m in brief.modules() {
        for f in m.focuses {
            homes.insert(f.id, m);
            let f = fill.focus(f);
            own.push(match brief.further.get(f.id) {
                Some(n) => further::pushed(f, *n),
                None => f,
            });
        }
    }
    let here = |key: &str| brief.modules.iter().any(|k| k == key);
    for c in crossings().iter().filter(|c| c.of.iter().all(|k| here(k))) {
        let second = focus_module(c.of[1]).expect("a known part");
        for f in c.focuses {
            homes.insert(f.id, second);
            own.push(fill.focus(f));
        }
    }
    // What was done in a part that is gone still counts, and its marks can still fade.
    let gone = brief
        .earlier()
        .flat_map(|m| m.focuses.iter().map(move |f| (m, f)));
    let met = (crossings().iter())
        .flat_map(|c| c.focuses.iter().map(|f| (focus_module(c.of[1]), f)))
        .filter_map(|(m, f)| Some((m?, f)));
    for (m, f) in gone.chain(met) {
        if brief.past.contains(f.id) && !own.iter().any(|o| o.id == f.id) {
            homes.insert(f.id, m);
            own.push(fill.focus(f));
        }
    }
    for m in brief.modules().chain(brief.earlier()) {
        spirits.extend(m.spirits.iter().map(|s| fill.spirit(s)));
        letters.extend(m.letters.iter().map(|l| fill.letter(l)));
    }
    // Links to work that is no longer part of the plan are cut.
    let there: BTreeSet<&'static str> = trunk::ids()
        .chain(own.iter().map(|f| f.id))
        .chain(base.late.focuses.iter().map(|f| f.id))
        .collect();
    let cut = |list: &'static [&'static str]| -> &'static [&'static str] {
        if list.iter().all(|k| there.contains(k)) {
            return list;
        }
        keep(list.iter().copied().filter(|k| there.contains(k)).collect())
    };
    for f in &mut own {
        (f.all, f.any) = (cut(f.all), cut(f.any));
        (f.not, f.lost) = (cut(f.not), cut(f.lost));
    }
    let late = FocusLate {
        focuses: keep(base.late.focuses.iter().map(|f| fill.focus(f)).collect()),
        spirits: base.late.spirits,
        letters: base.late.letters,
    };
    let heading = brief.modules.iter().find_map(|k| trees::heading(k));
    let (motto, limbs) = heading.unwrap_or((base.motto, base.limbs));
    let tree: &'static FocusTree = Box::leak(Box::new(FocusTree {
        motto,
        limbs,
        own: keep(own),
        spirits: keep(spirits),
        letters: keep(letters),
        late,
        trunk: std::array::from_fn(|i| FocusTrunk {
            name: fill.title(base.trunk[i].name),
            text: fill.text(base.trunk[i].text),
            more: fill.rewards(base.trunk[i].more),
        }),
        ..*base
    }));
    let mut plan = FocusPlan::build(tree);
    plan.homes = homes;
    plan
}

// ---- In a campaign ---------------------------------------------------------------------

impl World {
    /// The plan of a country as it stands today, with the parts it has now.
    pub fn focus_plan(&self, id: &CountryId) -> Option<&'static FocusPlan> {
        match self.focus_record(id).and_then(|r| r.brief.as_ref()) {
            Some(brief) => Some(brief.plan(id)),
            None => focus_plan(id),
        }
    }
    /// Set what missions ask for that hold on the day their part comes. Those of parts that
    /// stay keep what they had.
    pub(super) fn focus_set_further(
        &self,
        content: &Content,
        id: &CountryId,
        next: &mut FocusBrief,
        now: Option<&FocusBrief>,
    ) {
        let stays = |m: &FocusModule| now.is_some_and(|b| b.modules().any(|o| o.key == m.key));
        let fill = Fill(&next.words);
        let list = next.missions().filter_map(|(m, f)| {
            let n = match now.filter(|_| stays(m)) {
                Some(b) => b.further.get(f.id).copied(),
                None => self.focus_beyond(content, id, fill.conditions(f.needs)),
            };
            Some((f.id.to_string(), n?))
        });
        let list = list.collect();
        next.further = list;
    }
    pub(super) fn focus_brief_sound(&self, content: &Content, id: &CountryId) -> bool {
        self.focus_record(id)
            .and_then(|r| r.brief.as_ref())
            .is_none_or(|b| b.sound(content, id))
    }
    /// Give a country other parts for its plan. What it finished stays, work that has begun can
    /// be finished, and the rest of a part that goes disappears with it.
    pub fn focus_exchange(
        &mut self,
        content: &Content,
        id: &CountryId,
        mut next: FocusBrief,
    ) -> Result<(), String> {
        if !next.sound(content, id) {
            return Err("These parts do not make a plan.".into());
        }
        let (Some(old), Some(record)) = (self.focus_plan(id), self.focus_record(id).cloned())
        else {
            return Err("This government has no national plan.".into());
        };
        let before = record.brief.clone().unwrap_or_default();
        let kept = |f: &str| {
            let n = self.nation(id);
            n.completed.iter().any(|c| c == f)
                || n.agenda.as_ref().is_some_and(|a| a.id == f)
                || record.paused.iter().any(|p| p.focus == f)
                || record.waiting.iter().any(|w| w.focus == f)
        };
        let stays = |m: &&'static FocusModule| next.modules.iter().any(|k| k == m.key);
        // What is in the old plan and not in the new one, but was finished or begun.
        next.past = (old.focuses.iter())
            .filter(|f| old.homes.contains_key(f.id) && kept(f.id))
            .map(|f| f.id.to_string())
            .collect();
        next.gone = (before.gone.iter())
            .chain(before.modules.iter())
            .filter_map(|k| focus_module(k))
            .filter(|m| !stays(m))
            .filter(|m| {
                m.focuses.iter().any(|f| next.past.contains(f.id))
                    || record
                        .spirits
                        .iter()
                        .any(|x| m.spirits.iter().any(|s| s.key == x.key))
                    || record
                        .letters
                        .iter()
                        .any(|x| m.letters.iter().any(|l| l.key == x.key))
            })
            .map(|m| m.key.to_string())
            .collect();
        let crossing: BTreeSet<&str> = (crossings().iter())
            .flat_map(|c| c.focuses)
            .map(|f| f.id)
            .collect();
        let gone: BTreeSet<&str> = next
            .earlier()
            .flat_map(|m| m.focuses)
            .map(|f| f.id)
            .collect();
        next.past
            .retain(|f| gone.contains(f.as_str()) || crossing.contains(f.as_str()));
        next.built = Built::default();
        let came: Vec<&'static FocusModule> = (next.modules())
            .filter(|m| !before.modules.iter().any(|k| k == m.key))
            .collect();
        let went: Vec<&'static FocusModule> = before.modules().filter(|m| !stays(m)).collect();
        // A lasting mark of a part that goes, with no end of its own, goes with it.
        let ended: Vec<&str> = (went.iter())
            .flat_map(|m| m.spirits)
            .filter(|s| matches!(s.end, FocusSpiritEnd::Open | FocusSpiritEnd::Rule))
            .map(|s| s.key)
            .collect();
        for key in ended {
            self.end_focus_spirit(id, key);
        }
        self.focus_record_mut(id).brief = Some(next);
        let plan = self.focus_plan(id).expect("a checked brief");
        let known = |f: &String| plan.focus(f).is_some();
        let record = self.focus_record_mut(id);
        record.queue.retain(known);
        record.terms.retain(|f, _| known(f));
        record.missed.retain(|f, _| known(f));
        // The queue may have lost what later work in it builds on.
        self.focus_settle_queue(id);
        for m in &came {
            for s in m.spirits.iter().filter(|s| s.opening) {
                // A burden that was lifted once does not come back with its part.
                let lifted = (m.focuses.iter())
                    .filter(|f| f.rewards().any(|r| *r == FocusReward::EndSpirit(s.key)))
                    .any(|f| self.nation(id).completed.iter().any(|c| c == f.id));
                if !lifted {
                    self.begin_focus_spirit(content, id, s.key);
                }
            }
        }
        if id == &self.player && (!came.is_empty() || !went.is_empty()) {
            let list = |of: &[&FocusModule]| {
                let names: Vec<_> = of.iter().map(|m| m.name).collect();
                names.join(", ")
            };
            let mut text = "The country has changed, and its national plan with it.".to_string();
            if !came.is_empty() {
                text += &format!(" New: {}.", list(&came));
            }
            if !went.is_empty() {
                text += &format!(" Gone: {}. What was finished stays.", list(&went));
            }
            self.event(id, true, text);
        }
        Ok(())
    }
}
