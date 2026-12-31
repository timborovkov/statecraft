//! What each ambition asks for, measured by what the simulation already tracks.
//!
//! Every target here is an AUTHORED GAME VALUE.
use super::*;

fn at_least(
    label: impl Into<String>,
    current: impl Into<i64>,
    target: i64,
    hint: &'static str,
) -> AmbitionGoal {
    let current = current.into();
    AmbitionGoal {
        label: label.into(),
        current,
        target,
        met: current >= target,
        hint,
    }
}
fn at_most(
    label: impl Into<String>,
    current: impl Into<i64>,
    target: i64,
    hint: &'static str,
) -> AmbitionGoal {
    let goal = at_least(label, current, target, hint);
    AmbitionGoal {
        met: goal.current <= target,
        ..goal
    }
}

const PRESTIGE: &str = "Some national focuses and answers to events raise it.";
const SPHERE: &str =
    "Post envoys to smaller states on the Influence page until they follow your lead.";
const TREATIES: &str = "Bargain over a treaty on the page of that country.";
const TRADE: &str = "Diplomacy offers one to any government that likes you well enough.";
const SYSTEM: &str =
    "Government shows how the constitution can be changed. The Politics page has the laws.";

impl World {
    /// How far a country is from an ambition, given what the ambition is about there.
    pub fn ambition_progress(
        &self,
        content: &Content,
        id: &CountryId,
        ambition: Ambition,
        subject: &AmbitionSubject,
    ) -> Vec<AmbitionGoal> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let (Some(c), Some(n)) = (self.countries.get(id), state.nations.get(id)) else {
            return vec![];
        };
        let Some(p) = state.politics.countries.get(id) else {
            return vec![];
        };
        let approval = |target| {
            at_least(
                "Public approval",
                c.approval,
                target,
                "Politics shows which groups are unhappy, and what they want from you.",
            )
        };
        let legitimacy = |target| {
            at_least(
                "Legitimacy of the government",
                p.legitimacy,
                target,
                "Politics shows what your legitimacy rests on.",
            )
        };
        let unrest = |target| {
            at_most(
                "Unrest (ceiling)",
                p.unrest,
                target,
                "Politics shows what drives people into the streets.",
            )
        };
        let supplied = |target| {
            at_least(
                "Energy and food delivered (%)",
                c.report.energy_coverage.min(c.report.food_coverage),
                target,
                "Industry shows which goods run short, and what you can build or buy.",
            )
        };
        let debt = |target| {
            at_most(
                "Public debt, % of GDP (ceiling)",
                self.debt_share(content, id) / 100,
                target,
                "Public finance shows what you owe and what it costs. A surplus pays it back.",
            )
        };
        let output = |target| {
            at_least(
                "Output of the economy, % of 2000",
                self.grown(id) / 100,
                target,
                "Economy shows what holds growth back: power, roads, skills or trust.",
            )
        };
        let administration = |target| {
            at_least(
                "Tax administration",
                c.administration,
                target,
                "National focuses and laws for the civil service raise it.",
            )
        };
        let governed = |target| {
            at_least(
                "Regions under the government",
                self.governed(id),
                target,
                "Provinces shows who runs each region. A lost war, a breakaway or a vote takes one away.",
            )
        };
        let mood = |kind: GroupKind, label: &str, target| {
            let mood = p
                .groups
                .iter()
                .find(|g| g.kind == kind)
                .map_or(0, |g| g.mood);
            at_least(
                label,
                mood,
                target,
                "Politics shows what each group wants from you.",
            )
        };
        let treaties =
            |with: &CountryId| state.statecraft.treaties_between(id, with).count() as i64;
        // Great powers sign few treaties, so pacts count beside them.
        let bonds = |with: &CountryId| {
            let pacts = [Pact::Trade, Pact::Nonaggression, Pact::Alliance];
            let relation = state.relation(id, with);
            treaties(with)
                + relation.map_or(0, |r| {
                    pacts.iter().filter(|p| r.pacts.contains(p)).count() as i64
                })
        };
        let agreements = |target| {
            at_least(
                "Trade agreements",
                state.partners(id, Pact::Trade).len() as i64,
                target,
                TRADE,
            )
        };
        let coolest = |label: &str, target| {
            let view = (subject.partners.iter())
                .map(|o| state.opinion(id, o))
                .min();
            at_least(
                label,
                view.unwrap_or(0),
                target,
                "Diplomacy shows what each capital holds against you.",
            )
        };
        let heat = |target| {
            let dispute = subject.dispute.and_then(|f| state.statecraft.flashpoint(f));
            dispute.map(|f| {
                at_most(format!("Heat of the dispute: {} (ceiling)", f.id.label()), f.heat, target,
                    "World council > Flashpoints shows what heats it. Observers, better relations and talks cool it.")
            })
        };
        let wars_with_them = || {
            at_most(
                "Wars with them (ceiling)",
                (subject.partners.iter())
                    .filter(|o| state.at_war(id, o))
                    .count() as i64,
                0,
                "Offer a peace on the war page.",
            )
        };
        // Regions that fell behind, whatever they once lived on.
        let renewal = |group, label| {
            vec![
                at_least(
                    "Industry in these regions",
                    self.industry_in(&subject.places),
                    subject.mark(0),
                    "New factories go where roads and ports are good. Choose the region when you build.",
                ),
                at_least(
                    "Weakest roads, ports and grid among them",
                    self.weakest_network(&subject.places),
                    subject.mark(1),
                    "Select a region on the map and improve its roads, port or power grid.",
                ),
                mood(group, label, 55),
                debt(subject.mark(2)),
            ]
        };
        match ambition {
            Ambition::Peace => vec![
                at_most(
                    "Wars you are in (ceiling)",
                    state.wars_of(id).count() as i64,
                    0,
                    "Offer a peace on the war page. A ceasefire that costs something still ends it.",
                ),
                at_most(
                    "Uprisings (ceiling)",
                    (state.rebels.risings.iter())
                        .filter(|r| r.country == id.0)
                        .count() as i64,
                    0,
                    "Provinces > Uprisings shows what the fighters want: force, talks or home rule.",
                ),
                unrest(20),
                legitimacy(55),
                supplied(90),
            ],
            Ambition::Embargo => vec![
                supplied(95),
                approval(60),
                unrest(20),
                agreements(subject.mark(0)),
                output(subject.mark(1)),
            ],
            Ambition::Reunion => {
                let one_state = (state.unions.federations.iter()).any(|f| {
                    f.members.contains_key(id)
                        && subject.partners.iter().any(|o| f.members.contains_key(o))
                });
                let mut out = vec![
                    legitimacy(60),
                    at_least("Prestige", n.prestige, subject.mark(0), PRESTIGE),
                ];
                // Whoever has joined the other side in one state is past all this.
                if !one_state {
                    out.push(wars_with_them());
                    out.push(coolest("Opinion on the other side", 50));
                    let ties = (subject.partners.iter())
                        .map(|o| self.ties(id, o).min(Ties::Charge) as i64)
                        .min();
                    out.push(at_least(
                        "Diplomats in both capitals (1 a few officials, 2 open embassies)",
                        ties.unwrap_or(0),
                        Ties::Charge as i64,
                        "Ask for closer relations on the page of that country.",
                    ));
                    out.push(at_least(
                        "Treaties with the other side",
                        subject.partners.iter().map(treaties).sum::<i64>(),
                        2,
                        TREATIES,
                    ));
                }
                out
            }
            Ambition::Union => {
                let movements = || {
                    (state.independence.within(id)).filter(|m| !self.self_rule_claims(m).is_empty())
                };
                vec![
                    governed(subject.mark(0)),
                    at_most(
                        "Strongest movement for self-rule, % support (ceiling)",
                        movements()
                            .map(|m| self.self_rule_support(m))
                            .max()
                            .unwrap_or(0),
                        subject.mark(1),
                        "Provinces > Self-rule shows why people support each movement, and what you can offer.",
                    ),
                    at_most(
                        "Wrongs they remember (ceiling)",
                        movements().map(|m| m.memory).max().unwrap_or(0),
                        subject.mark(2),
                        "Refusals, bans and arrests are remembered for years. Quiet years heal them.",
                    ),
                    legitimacy(60),
                    unrest(20),
                ]
            }
            Ambition::Poverty => vec![
                output(subject.mark(2)),
                supplied(95),
                administration(subject.mark(0)),
                unrest(25),
                debt(subject.mark(1)),
            ],
            Ambition::OneExport => {
                let good = subject.good.unwrap_or(Good::Oil);
                let sold = self.national_industry(id).map_or(0, |m| {
                    m.exported[good.index()] * 100 / m.exported.iter().sum::<i64>().max(1)
                });
                vec![
                    at_most(
                        format!("Exports that are {}, % (ceiling)", good.lower()),
                        sold,
                        subject.mark(0),
                        "Build plants that make something else, and sell it abroad.",
                    ),
                    at_least(
                        "Plants that make other goods",
                        self.other_plants(id, good),
                        subject.mark(1),
                        "Industry shows what each plant costs and earns.",
                    ),
                    debt(subject.mark(2)),
                    supplied(90),
                    approval(55),
                ]
            }
            Ambition::Regime => vec![
                at_most(
                    "Free elections to answer to (ceiling)",
                    i64::from(self.is_competitive(content, id)),
                    0,
                    "This aim ends when the system of rule does.",
                ),
                legitimacy(60),
                at_least(
                    "Loyalty of the inner circle",
                    p.loyalty,
                    65,
                    "Politics shows who might turn against you. Money, posts and success keep them close.",
                ),
                at_least(
                    "Certainty about who comes next",
                    p.succession,
                    60,
                    "\"Settle the succession\" on the Politics page names who comes next.",
                ),
                unrest(20),
            ],
            Ambition::Opening => vec![
                at_least(
                    "Free elections",
                    i64::from(self.is_competitive(content, id)),
                    1,
                    SYSTEM,
                ),
                legitimacy(60),
                mood(GroupKind::Security, "Mood of the security services", 45),
                unrest(20),
                approval(55),
            ],
            Ambition::Dispute => (heat(subject.mark(0)).into_iter())
                .chain([
                    coolest("Coolest view on the other side", 10),
                    wars_with_them(),
                    at_least(
                        "Treaties with the other side",
                        subject.partners.iter().map(treaties).sum::<i64>(),
                        1,
                        TREATIES,
                    ),
                    approval(55),
                ])
                .collect(),
            Ambition::OldIndustry => renewal(GroupKind::Labour, "Mood of the workers"),
            Ambition::Regions => renewal(GroupKind::Farmers, "Mood of the farmers"),
            Ambition::Bridge => {
                let mut out = vec![coolest(
                    "Coolest view of you in the two capitals",
                    subject.mark(0),
                )];
                for o in &subject.partners {
                    let who = views::name(content, o);
                    out.push(at_least(
                        with_articles(&format!("Treaties and pacts with {who}")),
                        bonds(o),
                        2,
                        "Diplomacy offers trade agreements and pacts, and treaties to bargain over.",
                    ));
                }
                out.push(wars_with_them());
                out.push(at_least("Prestige", n.prestige, subject.mark(1),
                    "A bridge has to be respected at both ends. National focuses and events raise it."));
                out
            }
            Ambition::Survival => vec![
                at_most(
                    "Foreign masters (ceiling)",
                    i64::from(n.overlord.is_some()),
                    0,
                    "A protector decides for you. Earn the strength to do without one.",
                ),
                coolest(
                    "Coolest view of you among your large friends",
                    subject.mark(0),
                ),
                agreements(subject.mark(1)),
                at_least(
                    "Treaties in force",
                    (state.statecraft.treaties.iter())
                        .filter(|t| t.binds(id))
                        .count() as i64,
                    4,
                    TREATIES,
                ),
                debt(subject.mark(2)),
                approval(60),
            ],
            Ambition::Membership => {
                let org = subject.org.as_ref().and_then(|k| self.organisation(k));
                let seat = org.is_some_and(|o| o.member(&id.0).is_some_and(OrgMember::full));
                let name = org.map_or("the organisation", |o| o.short.as_str());
                vec![
                    at_least(
                        format!("Full member: {name}"),
                        i64::from(seat),
                        1,
                        "World council > Organisations shows how far the talks are, and which members hesitate.",
                    ),
                    administration(subject.mark(0)),
                    legitimacy(60),
                    debt(subject.mark(1)),
                    approval(55),
                ]
            }
            Ambition::CatchUp => vec![
                output(subject.mark(3)),
                administration(subject.mark(0)),
                at_least(
                    "Average roads, ports and grid",
                    self.average_infrastructure(id),
                    subject.mark(1),
                    "Select a region on the map and improve its roads, port or power grid.",
                ),
                debt(subject.mark(2)),
                approval(55),
            ],
            Ambition::Debt => vec![
                debt(subject.mark(0)),
                at_most(
                    "Unpaid bills, $M (ceiling)",
                    c.arrears.0,
                    0,
                    "Spend less than you earn, or borrow before the reserve is empty.",
                ),
                approval(50),
                unrest(25),
            ],
            Ambition::Supply => vec![
                at_least(
                    "Own energy, % of needs",
                    c.energy_capacity,
                    subject.mark(0),
                    "Build power stations and wells, or finish a national focus on energy.",
                ),
                at_least(
                    "Own food, % of needs",
                    c.food_capacity,
                    subject.mark(1),
                    "Farms, water and a national focus on food raise it.",
                ),
                supplied(97),
                debt(subject.mark(2)),
                approval(55),
            ],
            Ambition::Ageing => {
                let year = self.pension_year(&id.0);
                vec![
                    at_most(
                        "Hole in the pension system, 1/100 % of GDP (ceiling)",
                        year.gap,
                        subject.mark(0),
                        "Population > Pensions shows what age, contributions and benefits do to it.",
                    ),
                    at_least(
                        "Workers for every 100 pensioners",
                        year.payers * 100 / year.pensioners.max(1),
                        subject.mark(1),
                        "A later retirement age, work for everybody, children and newcomers raise it.",
                    ),
                    debt(subject.mark(2)),
                    approval(60),
                ]
            }
            Ambition::Prosperity => vec![
                approval(68),
                supplied(95),
                debt(20),
                at_most(
                    "Unpaid bills, $M (ceiling)",
                    c.arrears.0,
                    0,
                    "Spend less than you earn, or borrow before the reserve is empty.",
                ),
                at_least(
                    "Prestige",
                    n.prestige,
                    (content.strategy.as_ref())
                        .and_then(|s| s.nation(id))
                        .map_or(60, |p| i64::from(p.prestige + 10).clamp(40, 90)),
                    PRESTIGE,
                ),
                at_least(
                    "Finished national focuses",
                    n.completed.len() as i64,
                    30,
                    "",
                ),
            ],
            Ambition::Concert => {
                let size = self.scale(content, id);
                vec![
                    agreements(10),
                    at_least(
                        "Alliances",
                        state.partners(id, Pact::Alliance).len() as i64,
                        4,
                        "Warm a relationship first. An ally expects help in war.",
                    ),
                    at_least(
                        "Sphere weight",
                        self.sphere_weight(content, id),
                        (10 + size / 100).clamp(10, 30),
                        SPHERE,
                    ),
                    at_most(
                        "World tension (ceiling)",
                        state.tension,
                        30,
                        "Wars and crises raise it, anywhere in the world. It falls when they end.",
                    ),
                ]
            }
            Ambition::Hegemony => self.leading_goals(content, state, id),
        }
    }
    fn leading_goals(
        &self,
        content: &Content,
        state: &StrategyState,
        id: &CountryId,
    ) -> Vec<AmbitionGoal> {
        let size = self.scale(content, id);
        let opening = self.opening_rank(content, id) as i64;
        let rank = 1
            + (self.power_ranking(content).iter())
                .position(|s| &s.country == id)
                .unwrap_or(0) as i64;
        let triumphs = (state.concluded.iter())
            .filter(|w| w.winner.as_ref() == Some(id))
            .count()
            + state.clients(id).count();
        vec![
            // The five strongest must come first; a smaller power may settle for a seat
            // among the great ones.
            at_most(
                "Power rank",
                rank,
                (opening / 3).max(1),
                "The bars of the powers below show where others are ahead of you.",
            ),
            at_least(
                "Sphere weight",
                self.sphere_weight(content, id),
                if opening <= 1 {
                    80
                } else {
                    (12 + size / 80).clamp(12, 45)
                },
                SPHERE,
            ),
            at_least("Prestige", state.nations[id].prestige, 60, PRESTIGE),
            // The strongest power has to prove more than that it is strong.
            at_least(
                "Wars won or clients held",
                triumphs as i64,
                if opening <= 1 { 5 } else { 3 },
                "Win a war you lead, or take a smaller state under your protection.",
            ),
        ]
    }
}
