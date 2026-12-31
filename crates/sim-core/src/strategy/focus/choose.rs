//! Which parts the plan of a country is made of. Every rule here reads what the country is and
//! has today; none of them knows a country by name.
//!
//! The parts are chosen when a campaign begins. After that the government part follows the
//! system of rule at once, and the others are looked at once a year. A part only gives way
//! when another fits clearly better, so a plan does not change with every harvest.
use super::*;
use crate::strategy::economy::{EcoState, eco_table};
use crate::strategy::roster::{WorldPlan, WorldSituation, world_plans};

/// Days between two looks at the parts that change slowly.
const REVIEW: u32 = 365;
/// Two ways to live on visitors and customers from abroad are close to each other, so a country
/// gets the second only if it lives on nothing else.
const SERVICES: [&str; 3] = ["lives_tourism", "lives_transit", "lives_finance"];
/// Kinds of building behind the words `mine`, `estate` and `maker` where a country has none.
const NO_MINE: &str = "gold_mine";
const NO_ESTATE: &str = "garden_farm";
const NO_MAKER: &str = "food_works";

type Scores = Vec<(&'static str, i64)>;
fn plan_row(id: &CountryId) -> Option<&'static WorldPlan> {
    // Countries with a tree of their own are no part of this.
    trees::base_tree(id)?;
    world_plans().iter().find(|p| p.code == id.0)
}
fn key_of(situation: WorldSituation) -> &'static str {
    use WorldSituation as S;
    match situation {
        S::Broken => "broken",
        S::OilState => "oil",
        S::AfterPlan => "plan",
        S::RichAndCalm => "calm",
        S::Island => "isle",
        S::Inland => "inland",
        S::Young => "young",
        S::Middle => "middle",
    }
}
/// Workers by kind of building.
fn staff(e: &EcoState, code: &str) -> Vec<i64> {
    let mut all = vec![0; eco_table().kinds.len()];
    for b in e.places_of(code).flat_map(|p| &p.buildings) {
        all[usize::from(b.kind)] += b.staff;
    }
    all
}
fn of(scores: &Scores, key: &str) -> i64 {
    scores.iter().find(|s| s.0 == key).map_or(0, |s| s.1)
}
fn sorted(mut scores: Scores) -> Scores {
    scores.sort_by_key(|(key, score)| (std::cmp::Reverse(*score), *key));
    scores
}
fn two_best(scores: Scores) -> [&'static str; 2] {
    let list = sorted(scores);
    let first = list[0].0;
    let rest = || list.iter().skip(1);
    let apart = |k: &str| !(SERVICES.contains(&k) && SERVICES.contains(&first));
    let other = rest().find(|(k, v)| apart(k) && *v >= 80);
    [first, other.or(rest().next()).expect("several livings").0]
}

impl World {
    /// How much a country lives on each thing, in thousandths of what it sells, weighed with
    /// where its people work.
    fn focus_livings(&self, id: &CountryId, plan: &WorldPlan) -> Scores {
        let e = &self.st().economy;
        let table = eco_table();
        let Some(land) = e.lands.get(&id.0) else {
            return vec![];
        };
        let all = land.exports.iter().sum::<i64>().max(1);
        let sells = |goods: &[&str]| -> i64 {
            let of = |g: &&str| table.good(g).map_or(0, |g| land.exports[g]);
            goods.iter().map(of).sum::<i64>() * 1000 / all
        };
        let staff = staff(e, &id.0);
        let hands = staff.iter().sum::<i64>().max(1);
        let work = |kinds: &[&str]| -> i64 {
            let of = |k: &&str| table.kind(k).map_or(0, |k| staff[k]);
            kinds.iter().map(of).sum::<i64>() * 1000 / hands
        };
        let part = |v: i64, percent: i64| v * percent / 100;
        let coast = e.places_of(&id.0).any(|p| province_has_coast(&p.id));
        let rich = plan.wealth == 3;
        // Goods of a landlocked neighbour have to pass through.
        let gate = coast
            && plan.near.iter().any(|n| {
                let mut there = e.places_of(n).peekable();
                there.peek().is_some() && !there.any(|p| province_has_coast(&p.id))
            });
        let office = sells(&["business"]);
        let troubled = self.st().wars_of(id).next().is_some() || self.polity(id).unrest >= 45;
        let guests = part(office, if coast { 80 } else { 56 });
        let guests = part(guests, if rich { 55 } else { 100 });
        vec![
            (
                "lives_oil",
                sells(&["oil", "gas"]) + part(sells(&["fuel"]), 60),
            ),
            (
                "lives_mines",
                part(
                    sells(&[
                        "coal",
                        "iron_ore",
                        "copper",
                        "bauxite",
                        "rare_metals",
                        "gold",
                        "uranium",
                        "phosphates",
                    ]),
                    140,
                ) + part(sells(&["aluminium"]), 60),
            ),
            (
                "lives_estates",
                part(
                    sells(&["coffee", "fibres", "sugar", "tobacco", "rubber"]),
                    120,
                ) + part(sells(&["produce"]), 80)
                    + part(
                        work(&[
                            "coffee_estate",
                            "fibre_estate",
                            "sugar_estate",
                            "tobacco_estate",
                            "rubber_estate",
                            "garden_farm",
                        ]),
                        50,
                    ),
            ),
            (
                "lives_herds",
                part(sells(&["grain", "meat"]), 160) + work(&["grain_farm", "ranch"]),
            ),
            (
                "lives_nature",
                part(sells(&["fish"]), 130)
                    + part(sells(&["timber"]), 110)
                    + part(work(&["fishery", "logging"]), 50),
            ),
            (
                "lives_sewing",
                sells(&["clothes", "household", "furniture", "fine_clothes"]),
            ),
            (
                "lives_works",
                sells(&[
                    "machine_tools",
                    "engines",
                    "electrical",
                    "chips",
                    "computers",
                    "electronics",
                    "cars",
                    "appliances",
                    "medicines",
                    "steel",
                    "chemicals",
                    "plastics",
                    "paper",
                ]),
            ),
            (
                "lives_tourism",
                part(guests, if troubled { 60 } else { 100 }),
            ),
            (
                "lives_transit",
                // Without a harbour there is nothing to build.
                if coast {
                    part(office, if gate { 72 } else { 28 })
                        + if gate { 60 } else { 0 }
                        + part(work(&["port"]), 200)
                } else {
                    0
                },
            ),
            ("lives_finance", part(office, if rich { 94 } else { 34 })),
            // A country that lives on its emigrants still has a second living.
            ("lives_sent", part(land.arrived * 1000 / all, 35).min(600)),
        ]
    }
    /// How heavy each trouble weighs.
    fn focus_troubles(&self, content: &Content, id: &CountryId, plan: &WorldPlan) -> Scores {
        let s = self.st();
        let years = i64::from(self.day.units().saturating_sub(campaign_start(content))) / 365;
        let fought = i64::from([0, 0, 380, 600][plan.tension.clamp(0, 3) as usize]);
        let armed = s.rebels.against(&id.0).any(|r| r.armed());
        let war = armed || s.wars_of(id).next().is_some();
        let restive = (s.provinces_of(&id.0))
            .filter(|(p, _)| !s.rebels.home_rule.contains_key(*p))
            .map(|(p, _)| {
                let old = province_profile(p).map_or(0, |f| f.restive);
                old.max(s.rebels.anger.get(p).copied().unwrap_or(0) / 3)
            })
            .max()
            .unwrap_or(0);
        let deaths = land_facts(&id.0).map_or(0, |f| f.deaths[6..9].iter().sum::<i64>() / 3);
        let coldest = (plan.near.iter())
            .map(|n| s.opinion(id, &CountryId((*n).into())))
            .min()
            .unwrap_or(0);
        vec![
            (
                "trouble_war",
                if war {
                    600
                } else {
                    (fought - years * 60).max(0)
                },
            ),
            ("trouble_leave", i64::from(restive) * 25),
            (
                "trouble_debt",
                ((self.debt_share(content, id) - 3500) / 12).clamp(0, 700),
            ),
            (
                "trouble_fever",
                ((deaths - 600) * 10 / 18 - years * 20).clamp(0, 900),
            ),
            (
                "trouble_rival",
                if coldest <= -20 {
                    i64::from(-coldest) * 9 + 40
                } else {
                    0
                },
            ),
            // Weather troubles everybody: it is what remains where nothing worse does.
            (
                "trouble_weather",
                140 + if plan.near.is_empty() { 140 } else { 0 }
                    + if plan.wealth == 0 { 60 } else { 0 },
            ),
        ]
    }
    fn focus_situation(
        &self,
        id: &CountryId,
        plan: &WorldPlan,
        now: Option<&'static str>,
        livings: &Scores,
    ) -> &'static str {
        let s = self.st();
        let oil = of(livings, "lives_oil");
        let Some(now) = now else {
            return key_of(plan.situation);
        };
        let rising = |least: RebelStage| s.rebels.against(&id.0).any(|r| r.stage >= least);
        let quiet = !rising(RebelStage::Bands) && self.polity(id).unrest < 40;
        let settled = || {
            if oil >= 600 {
                "oil"
            } else {
                key_of(plan.otherwise)
            }
        };
        match now {
            "broken" if !quiet => now,
            "broken" => settled(),
            _ if rising(RebelStage::CivilWar) => "broken",
            "oil" if oil >= 250 => now,
            _ => settled(),
        }
    }
    fn focus_rule_part(
        &self,
        id: &CountryId,
        plan: &WorldPlan,
        now: Option<&'static str>,
        situation: &str,
    ) -> &'static str {
        use Regime as G;
        if situation == "broken" {
            return "rule_rebuilt";
        }
        match self.polity(id).regime {
            G::AbsoluteMonarchy => "rule_crown",
            G::SingleParty | G::Theocracy => "rule_party",
            G::Personalist | G::Military => "rule_strong",
            _ => match now {
                None if plan.settled => "rule_settled",
                Some("rule_settled") => "rule_settled",
                _ => "rule_young",
            },
        }
    }
    /// Every focus of a part is finished, closed or missed.
    fn focus_part_spent(&self, content: &Content, id: &CountryId, part: &FocusModule) -> bool {
        part.focuses.iter().all(|f| {
            matches!(
                self.focus_status(content, id, f.id),
                FocusStatus::Done(_) | FocusStatus::Closed(_)
            )
        })
    }
    /// The parts and names that suit a country today, starting from those it has.
    pub(super) fn focus_fitting(
        &self,
        content: &Content,
        id: &CountryId,
        now: Option<&FocusBrief>,
    ) -> Option<FocusBrief> {
        let plan = plan_row(id)?;
        let livings = self.focus_livings(id, plan);
        if livings.is_empty() {
            return None;
        }
        let has = |slot| now.and_then(|b| b.module(slot)).map(|m| m.key);
        let situation = self.focus_situation(id, plan, has(FocusSlot::Situation), &livings);
        let rule = self.focus_rule_part(id, plan, has(FocusSlot::Government), situation);
        let lives: Vec<&'static str> = match now {
            None => two_best(livings).to_vec(),
            Some(b) => {
                let mut old: Vec<&'static str> = (b.modules())
                    .filter(|m| m.slot == FocusSlot::Living)
                    .map(|m| m.key)
                    .collect();
                let weakest = (0..old.len()).min_by_key(|i| (of(&livings, old[*i]), *i))?;
                let score = of(&livings, old[weakest]);
                let new = (sorted(livings).into_iter())
                    .find(|(k, _)| !old.contains(k))
                    .filter(|(_, v)| *v >= score * 8 / 5 + 150);
                if let Some((key, _)) = new {
                    old[weakest] = key;
                }
                old
            }
        };
        let troubles = self.focus_troubles(content, id, plan);
        let trouble = match now.and_then(|b| b.module(FocusSlot::Trouble)) {
            None => sorted(troubles)[0].0,
            Some(old) => {
                let spent = self.focus_part_spent(content, id, old);
                let score = if spent { 100 } else { of(&troubles, old.key) };
                (sorted(troubles).into_iter())
                    .find(|(k, _)| *k != old.key)
                    .filter(|(_, v)| *v >= score * 8 / 5 + 100)
                    .map_or(old.key, |(k, _)| k)
            }
        };
        let mut keys = vec![situation, plan.area];
        keys.extend(lives);
        keys.extend([rule, trouble]);
        if now.is_some_and(|b| b.modules().map(|m| m.key).eq(keys.iter().copied())) {
            return None;
        }
        let words = self.focus_words(content, id, plan, now, trouble);
        Some(FocusBrief::new(
            keys.into_iter().map(String::from).collect(),
            words,
        ))
    }
    fn focus_words(
        &self,
        content: &Content,
        id: &CountryId,
        plan: &WorldPlan,
        now: Option<&FocusBrief>,
        trouble: &str,
    ) -> BTreeMap<String, String> {
        let table = eco_table();
        let e = &self.st().economy;
        let staff = staff(e, &id.0);
        // The busiest building of some kinds, and the good it is for.
        let busiest = |fits: &dyn Fn(&str, &str) -> bool, none: &'static str| {
            let best = (0..staff.len())
                .filter(|k| staff[*k] > 0 && fits(&table.kinds[*k].category, &table.kinds[*k].id))
                .max_by_key(|k| (staff[*k], std::cmp::Reverse(*k)))
                .or_else(|| table.kind(none))
                .expect("a kind of the table");
            let kind = &table.kinds[best];
            (kind.id.clone(), kind.main)
        };
        let (mine, ore) = busiest(
            &|c, k| c == "mine" && !["oil_field", "gas_field"].contains(&k),
            NO_MINE,
        );
        let (estate, crop) = busiest(
            &|_, k| k.ends_with("_estate") && k != "housing_estate" || k == NO_ESTATE,
            NO_ESTATE,
        );
        // Works that run in lines; workshops, yards and arms are another matter.
        let (maker, _) = busiest(
            &|c, k| {
                c == "industry"
                    && !["refinery", "shipyard", "luxury_works"].contains(&k)
                    && !["arms", "munition", "tank", "aircraft", "missile"]
                        .iter()
                        .any(|w| k.starts_with(w))
            },
            NO_MAKER,
        );
        let named = |g: usize| match table.goods[g].id.as_str() {
            "rare_metals" => "metal ore".to_string(),
            "fibres" => "cotton".to_string(),
            "produce" => "fruit".to_string(),
            "coffee" if table.kinds.iter().any(|k| k.id == "coffee_estate") => {
                "coffee and tea".to_string()
            }
            _ => table.goods[g].name.to_lowercase(),
        };
        // Provinces, in the order of their ids so that equal ones never change places.
        let mut homes: Vec<&'static ProvinceProfile> = (e.places_of(&id.0))
            .filter_map(|p| province_profile(&p.id))
            .collect();
        homes.sort_by(|a, b| a.id.cmp(&b.id));
        let seat = seat_province(id);
        let said = |p: Option<&&'static ProvinceProfile>| {
            let name = p.map_or(plan.capital, |p| p.name.as_str());
            match name.strip_prefix("The ") {
                Some(rest) => format!("the {rest}"),
                None => name.to_string(),
            }
        };
        let away = || homes.iter().filter(|p| Some(p.id.as_str()) != seat);
        let second = away().max_by_key(|p| p.people);
        let poorest = (away())
            .min_by_key(|p| i64::from(p.economy) * 1000 / i64::from(p.people).max(1))
            .or(second);
        let restive = (away())
            .filter(|p| p.restive > 0)
            .max_by_key(|p| p.restive)
            .or(poorest);
        let coast = (homes.iter())
            .filter(|p| province_has_coast(&p.id))
            .max_by_key(|p| p.people);
        let [near, next] = self.focus_neighbours(content, id, plan);
        let region = plan.region;
        let rules = content.strategy.as_ref().expect("strategy rules");
        let place = |c: &str| crate::strategy::views::with_articles(&target_name(content, c));
        let mid = |c: &str| {
            let text = place(c);
            text.strip_prefix("The ")
                .map(|rest| format!("the {rest}"))
                .unwrap_or(text)
        };
        // A mission asks for more than the country sells today, in reach of its own works. One
        // point would come by itself, as shares are rounded.
        let goal = |good: &str| {
            let share = self.focus_export_share(id, good).clamp(0, 97);
            (share + (2 + share / 8).min(5)).min(99).to_string()
        };
        let fresh: [(&str, String); FOCUS_WORDS.len()] = [
            ("land", mid(&id.0)),
            ("capital", plan.capital.to_string()),
            ("second", said(second)),
            ("poorest", said(poorest)),
            ("restive", said(restive)),
            ("coast", said(coast)),
            ("near_name", mid(&near)),
            ("near", near),
            ("next_name", mid(&next)),
            ("next", next),
            ("region_name", rules.regions[region].clone()),
            ("region", region.to_string()),
            ("ore_name", named(ore)),
            ("ore", table.goods[ore].id.clone()),
            ("mine", mine),
            ("crop_name", named(crop)),
            ("crop", table.goods[crop].id.clone()),
            ("estate", estate),
            ("maker", maker),
            ("ore_goal", goal(&table.goods[ore].id)),
            ("fuel_goal", goal("fuel")),
            ("meat_goal", goal("meat")),
            ("machine_tools_goal", goal("machine_tools")),
        ];
        let same_ore = now.is_some_and(|b| b.word("ore") == Some(table.goods[ore].id.as_str()));
        // The neighbours a plan began with stay, unless the quarrel is with another one now.
        // So does every goal, or it would run away from a country that comes closer to it.
        let quarrel = trouble == "trouble_rival";
        let stays = |k: &str| match k {
            "near" | "near_name" | "next" | "next_name" => !quarrel,
            "ore_goal" => same_ore,
            "fuel_goal" | "meat_goal" | "machine_tools_goal" => true,
            _ => false,
        };
        (fresh.into_iter())
            .map(|(k, v)| {
                let old = now.and_then(|b| b.word(k)).filter(|_| stays(k));
                (k.to_string(), old.map_or(v, String::from))
            })
            .collect()
    }
    /// The friendliest and the coldest neighbour. Where fewer than two share a border, the
    /// nearest countries stand in.
    fn focus_neighbours(&self, content: &Content, id: &CountryId, plan: &WorldPlan) -> [String; 2] {
        let s = self.st();
        let known = |c: &str| c != id.0 && s.nations.contains_key(&CountryId(c.into()));
        let mut list: Vec<&str> = (plan.near.iter().copied()).filter(|c| known(c)).collect();
        list.sort_unstable();
        list.dedup();
        let opinion = |c: &str| s.opinion(id, &CountryId(c.into()));
        let near = (list.iter().copied()).max_by_key(|c| (opinion(c), std::cmp::Reverse(*c)));
        if list.len() < 2 {
            let far = |at: [i64; 2]| {
                let round = (at[0] - plan.capital_at[0]).abs();
                let east = round.min(3600 - round);
                let north = at[1] - plan.capital_at[1];
                east * east + north * north
            };
            let mut others: Vec<(i64, &str)> = (content.countries.iter())
                .filter(|c| known(&c.id.0) && !list.contains(&c.id.0.as_str()))
                .filter_map(|c| {
                    Some((far(land_facts(&c.id.0)?.at.map(i64::from)), c.id.0.as_str()))
                })
                .collect();
            others.sort_unstable();
            list.extend(others.iter().take(2 - list.len()).map(|o| o.1));
        }
        let near = near.unwrap_or(list[0]);
        let next = (list.iter().copied())
            .filter(|c| *c != near)
            .min_by_key(|c| (opinion(c), *c))
            .expect("two countries");
        [near.to_string(), next.to_string()]
    }
    /// The first day: every country without a tree of its own gets its parts, and the burdens
    /// they start with. Campaigns from before the parts keep the plan they had.
    pub(crate) fn open_focus_parts(&mut self, content: &Content) {
        let Some(state) = self.strategy.as_ref() else {
            return;
        };
        let ids: Vec<CountryId> = state.focuses.nations.keys().cloned().collect();
        let day = self.day;
        for id in ids {
            let Some(brief) = self.focus_fitting(content, &id, None) else {
                continue;
            };
            debug_assert!(brief.sound(content, &id), "{id:?}: {brief:?}");
            let record = self.focus_record_mut(&id);
            let old: Vec<String> = record.spirits.drain(..).map(|s| s.key).collect();
            if let Some(plan) = focus_plan(&id) {
                for s in old.iter().filter_map(|k| plan.spirit(k)) {
                    for (kind, _) in s.effects {
                        self.nation_mut(&id).set_modifier(s.name, *kind, 0);
                    }
                }
            }
            self.focus_record_mut(&id).brief = Some(brief);
            let plan = self.focus_plan(&id).expect("a plan of parts");
            for s in plan.tree.all_spirits().filter(|s| s.opening) {
                self.focus_record_mut(&id).spirits.push(NationalSpirit {
                    key: s.key.into(),
                    since: day,
                    until: match s.end {
                        FocusSpiritEnd::Years(y) => Some(CampaignDay::new(day.units() + 365 * y)),
                        _ => None,
                    },
                });
                for (kind, amount) in s.effects {
                    self.nation_mut(&id).set_modifier(s.name, *kind, *amount);
                }
            }
        }
    }
    /// Exchange parts that no longer fit. `now` when the system of rule has just changed;
    /// otherwise once a year, on a day that differs between countries.
    pub(super) fn focus_review(&mut self, content: &Content, id: &CountryId, now: bool) {
        let Some(brief) = self.focus_record(id).and_then(|r| r.brief.clone()) else {
            return;
        };
        // Parts that were put together by hand stay as they are.
        if brief.module(FocusSlot::Situation).is_none() {
            return;
        }
        let turn = id.0.bytes().fold(0, |n, b| n * 26 + u32::from(b)) % REVIEW;
        if !now && self.day.units() % REVIEW != turn {
            return;
        }
        if let Some(next) = self.focus_fitting(content, id, Some(&brief)) {
            let done = self.focus_exchange(content, id, next);
            debug_assert!(done.is_ok(), "{id:?}: {done:?}");
        }
    }
}
fn campaign_start(content: &Content) -> u32 {
    content.start_day().map_or(0, |d| d.units())
}
