//! The world of 1 January 2000, from the tables in `facts/nuclear.rs`.
use super::*;

simple_enum!(
    /// How firmly the public record supports a statement.
    RecordBasis { Known => "Public fact", Reported => "Widely reported, not confirmed", Authored => "Game value" }
);
/// One statement about a country, by code.
pub struct NuclearRecord {
    pub code: &'static str,
    pub basis: RecordBasis,
    pub text: &'static str,
}
/// What the public record says about a country.
pub fn nuclear_record(code: &str) -> impl Iterator<Item = &'static NuclearRecord> + '_ {
    NUCLEAR_RECORD.iter().filter(move |r| r.code == code)
}

pub(in crate::strategy) fn nuclear_civil(code: &str) -> Option<i32> {
    let known = CIVIL_NUCLEAR.iter().find(|x| x.0 == code).map(|x| x.1);
    known.or_else(|| power_kit(code).map(|k| k.nuclear.civil))
}

impl NuclearState {
    pub fn opening(content: &Content) -> Self {
        let (Some(rules), Ok(start)) = (&content.strategy, content.start_day()) else {
            return Self::default();
        };
        let has = |id: &CountryId| rules.nation(id).is_some();
        let c = |code: &str| CountryId(code.into());
        let nations: BTreeMap<CountryId, NuclearNation> = rules
            .nations
            .iter()
            .map(|p| {
                let id = &p.country;
                let code = id.0.as_str();
                let mut n = NuclearNation::blank(start);
                let kit = power_kit(code).map(|k| &k.nuclear);
                let force = NUCLEAR_FORCES
                    .iter()
                    .find(|f| f.0 == code)
                    .map(|f| (f.1, f.2))
                    .or_else(|| kit.and_then(|k| k.force));
                if let Some((legs, warning)) = force {
                    n.warning = warning;
                    n.tested = true;
                    for (l, strength) in n.legs.iter_mut().zip(legs) {
                        if strength > 0 {
                            *l = NuclearForce {
                                strength,
                                quality: 60 + warning / 5,
                                readiness: 45,
                                baseline: strength,
                            };
                        }
                    }
                } else if p.nuclear {
                    n.legs[2] = NuclearForce {
                        strength: 3,
                        quality: 50,
                        readiness: 45,
                        baseline: 3,
                    };
                }
                n.civil = nuclear_civil(code).unwrap_or(5);
                n.policy.reactors = opening_reactor_law(code);
                let regime = content
                    .country(id)
                    .map_or(Regime::Parliamentary, |d| d.regime.clone());
                n.authority = natural_authority(&regime);
                let known = |list: &[&str]| list.contains(&code);
                if let Some((_, own)) = UMBRELLAS.iter().find(|u| u.0 == code) {
                    n.policy.purpose = NuclearPurpose::Allies;
                    n.policy.umbrella = (own.iter().copied())
                        .chain(sheltered_powers())
                        .map(c)
                        .filter(has)
                        .collect();
                    n.policy.exports = NuclearExports::Strict;
                }
                n.policy.hosts = OPENING_HOSTS
                    .into_iter()
                    .filter(|(h, guest)| *guest == code && (has(&c(h)) || rules.minor(h).is_some()))
                    .map(|(h, _)| h.into())
                    .collect();
                if let Some((_, openness)) = OPENNESS.iter().find(|x| x.0 == code) {
                    n.policy.openness = *openness;
                }
                if known(&LIMITED_ARSENALS) {
                    n.aim = NuclearAim::Warfighting;
                    n.shield = OPENING_SHIELD;
                }
                if let Some((_, doctrine)) = DECLARED_DOCTRINES.iter().find(|x| x.0 == code) {
                    n.declared = *doctrine;
                    n.doctrine = *doctrine;
                }
                if known(&SHARED_LAUNCH_ORDERS) {
                    n.authority = LaunchAuthority::LeaderAndMinister;
                }
                n.renounced = known(&RENOUNCED);
                if let Some((_, stage, progress)) = FROZEN_PROGRAMMES.iter().find(|x| x.0 == code) {
                    n.policy.inspectors = false;
                    n.programme = Some(NuclearProgramme {
                        stage: *stage,
                        progress: *progress,
                        effort: ProgrammeEffort::Slow,
                        open: false,
                        cover: true,
                        frozen: true,
                        help: None,
                        started: start,
                        // The programme's past was public; its present was the question.
                        known: rules
                            .nations
                            .iter()
                            .filter(|x| &x.country != id)
                            .map(|x| (x.country.clone(), 45))
                            .collect(),
                        exposed: false,
                    });
                }
                if known(&OUTSIDE_NPT) {
                    n.policy.inspectors = false;
                } else {
                    n.accords.insert(
                        NuclearAccord::NonProliferation,
                        AccordStanding::since(AccordStage::Member, start),
                    );
                }
                let ban = if known(&TEST_BAN_RATIFIED) {
                    AccordStage::Member
                } else if known(&TEST_BAN_UNSIGNED) {
                    AccordStage::Outside
                } else {
                    AccordStage::Signed
                };
                n.accords
                    .insert(NuclearAccord::TestBan, AccordStanding::since(ban, start));
                (id.clone(), n)
            })
            .collect();
        let mut hotlines: Vec<(CountryId, CountryId)> = HOTLINES
            .into_iter()
            .map(|(a, b)| (c(a), c(b)))
            .filter(|(a, b)| has(a) && has(b))
            .collect();
        hotlines.sort();
        Self {
            nations,
            smaller: SMALLER_ARSENALS
                .into_iter()
                .filter(|x| rules.minor(x.0).is_some())
                .map(|(code, strength, declared)| {
                    (code.into(), SmallerArsenal { strength, declared })
                })
                .collect(),
            hotlines,
            ..Default::default()
        }
    }
    /// The arms-limitation treaties between the two largest arsenals, as one text.
    pub(in crate::strategy) fn opening_treaty(
        &self,
        id: u64,
        start: CampaignDay,
    ) -> Option<Treaty> {
        let [one, other] = LIMITED_ARSENALS.map(|c| CountryId(c.into()));
        let gives = |c: &CountryId| -> Option<Vec<TreatyArticle>> {
            let n = self.nations.get(c).filter(|n| n.armed())?;
            Some(
                [
                    NuclearArticle::Limit {
                        cap: round_to_five(n.total()),
                    },
                    NuclearArticle::ShieldLimit,
                    NuclearArticle::Inspections,
                ]
                .into_iter()
                .map(TreatyArticle::Nuclear)
                .collect(),
            )
        };
        Some(Treaty {
            id,
            a_gives: gives(&one)?,
            b_gives: gives(&other)?,
            a: one,
            b: other,
            signed: start,
            expires: CampaignDay::new(start.units() + 3650),
            years: 10,
            imposed: false,
        })
    }
}
