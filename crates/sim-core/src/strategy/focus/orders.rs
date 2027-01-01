//! Prices, rules and consequences of orders about the national plan.
use super::*;

impl World {
    pub(in crate::strategy) fn focus_terms(
        &self,
        content: &Content,
        id: &CountryId,
        order: &FocusOrder,
    ) -> Result<Quote, String> {
        if let FocusOrder::Agree { focus, set } = order {
            return self.contract_terms(content, id, focus, *set);
        }
        if let FocusOrder::Street { answer } = order {
            return self.street_terms(content, id, *answer);
        }
        if let FocusOrder::Aim { aim, set } = order {
            return self.state_target_terms(content, id, *aim, *set);
        }
        let mut q = Quote::default();
        let nation = self.nation(id);
        let plan = self
            .focus_plan(id)
            .ok_or("This government has no national plan.")?;
        let empty = FocusRecord::default();
        let record = self.focus_record(id).unwrap_or(&empty);
        let title = |f: &str| self.focus_title(content, id, f);
        let rewards = |list: &mut Vec<String>, f: &NationalFocus| {
            list.extend(f.rewards().map(|r| self.focus_reward_text(content, id, r)));
            let shut: Vec<&str> = plan
                .rivals(f.id)
                .iter()
                .filter(|r| !nation.completed.iter().any(|c| c == **r))
                .filter_map(|r| plan.focus(r))
                .map(|r| r.name)
                .collect();
            if !shut.is_empty() {
                list.push(format!("Closes: {}", shut.join(", ")));
            }
        };
        match order {
            FocusOrder::Start { focus } => {
                let status = self.focus_status(content, id, focus);
                let left = match status {
                    FocusStatus::Done(_) => return Err("Already completed.".into()),
                    FocusStatus::Running(..) => return Err("Already under way.".into()),
                    FocusStatus::Locked(why) => return Err(why.join(" ")),
                    FocusStatus::Closed(why) => return Err(why),
                    FocusStatus::Paused(done, days) => Some(days - done),
                    FocusStatus::Open => None,
                };
                let f = plan.focus(focus).ok_or("Unknown focus.")?;
                if f.is_mission() {
                    return Err("A mission is claimed, not started.".into());
                }
                if let Some(active) = &nation.agenda {
                    return Err(format!(
                        "One national focus at a time; {} finishes {}.",
                        title(&active.id),
                        spelled(active.ready)
                    ));
                }
                if left.is_none() {
                    if let Some(why) = self.contract_stops(id, f) {
                        return Err(why);
                    }
                    let (influence, cash) = self.focus_price(id, f);
                    q.influence = influence;
                    q.cash = Money(-self.share_in_cash(content, id, -cash));
                }
                q.days = Some(left.unwrap_or(f.days));
                if left.is_none() && f.is_great() {
                    q.lines.extend(self.mandate_lines(id));
                }
                if left.is_none() {
                    q.lines.extend(self.contract_lines(id, f));
                    q.lines.extend(self.street_line(id, f));
                }
                rewards(&mut q.lines, f);
            }
            FocusOrder::Queue { focus } => {
                let f = plan.focus(focus).ok_or("Unknown focus.")?;
                if f.is_mission() {
                    return Err("A mission is claimed, not queued.".into());
                }
                if record.queue.contains(focus) {
                    return Err("Already in line.".into());
                }
                if record.queue.len() >= FOCUS_QUEUE {
                    return Err(format!("At most {FOCUS_QUEUE} focuses can wait in line."));
                }
                match self.focus_status(content, id, focus) {
                    FocusStatus::Done(_) => return Err("Already completed.".into()),
                    FocusStatus::Running(..) => return Err("Already under way.".into()),
                    FocusStatus::Closed(why) => return Err(why),
                    _ => {}
                }
                let coming = |k: &&'static str| {
                    nation.completed.iter().any(|c| c == *k)
                        || record.queue.iter().any(|c| c == *k)
                        || nation.agenda.as_ref().is_some_and(|a| a.id == **k)
                };
                let missed = |k: &&'static str| record.missed.contains_key(*k);
                if !f.lost.is_empty() && !f.lost.iter().any(missed) {
                    return Err("It opens only if a mission is missed.".into());
                }
                if !f.all.iter().all(&coming) || !f.any.is_empty() && !f.any.iter().any(coming) {
                    return Err("Put the focuses it needs in line first.".into());
                }
                if let Some(r) = plan
                    .rivals(focus)
                    .iter()
                    .find(|r| record.queue.iter().any(|q| q == **r))
                {
                    return Err(format!("{} is in line and rules this out.", title(r)));
                }
                let (influence, cash) = self.focus_price(id, f);
                q.lines
                    .push("Starts by itself as soon as its turn comes".into());
                q.lines.push(format!(
                    "Paid on that day, at today's price: {influence} influence and {}",
                    money_text(-self.share_in_cash(content, id, -cash))
                ));
            }
            FocusOrder::Unqueue { focus } => {
                if !record.queue.contains(focus) {
                    return Err("It is not in line.".into());
                }
                q.lines.push("Leaves the line; nothing was paid yet".into());
            }
            FocusOrder::Pause => {
                let active = nation.agenda.as_ref().ok_or("No focus is under way.")?;
                let f = plan
                    .focus(&active.id)
                    .ok_or("Work from an earlier plan can only be finished.")?;
                if record.paused.len() >= FOCUS_PAUSED {
                    return Err(format!(
                        "{FOCUS_PAUSED} focuses are laid aside already. Finish or abandon one."
                    ));
                }
                let worked = self.day.units().saturating_sub(active.started.units());
                q.lines.push(format!(
                    "{} is laid aside; {worked} days of work are kept",
                    f.name
                ));
                q.lines.push("Taking it up again costs nothing".into());
            }
            FocusOrder::Abandon { focus } => {
                let running = nation.agenda.as_ref().is_some_and(|a| &a.id == focus);
                if !running && !record.paused.iter().any(|p| &p.focus == focus) {
                    return Err("That focus is not under way.".into());
                }
                q.lines.push(format!("−{FOCUS_BROKEN_PRICE} prestige"));
                q.lines
                    .push("What it cost is lost, and so is the work done".into());
            }
            FocusOrder::Claim { focus } => {
                let f = plan
                    .focus(focus)
                    .filter(|f| f.is_mission())
                    .ok_or("Only missions are claimed.")?;
                match self.focus_status(content, id, focus) {
                    FocusStatus::Open => {}
                    FocusStatus::Done(_) => return Err("Already claimed.".into()),
                    FocusStatus::Locked(why) => return Err(why.join(" ")),
                    FocusStatus::Closed(why) => return Err(why),
                    _ => return Err("Not now.".into()),
                }
                rewards(&mut q.lines, f);
            }
            FocusOrder::Aim { .. } | FocusOrder::Agree { .. } | FocusOrder::Street { .. } => {}
            FocusOrder::Answer { letter, answer } => {
                let (l, _) = self
                    .focus_desk(id)
                    .into_iter()
                    .find(|(_, p)| p.id == *letter)
                    .ok_or("That letter has been answered.")?;
                let (_, list) = l.answers.get(*answer).ok_or("Unknown answer.")?;
                q.lines
                    .extend(list.iter().map(|r| self.focus_reward_text(content, id, r)));
            }
        }
        Ok(q)
    }
    /// Influence in the quote is already charged; cash is not.
    pub(in crate::strategy) fn focus_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &FocusOrder,
        quote: &Quote,
    ) {
        match order {
            FocusOrder::Start { focus } => self.focus_begin(content, id, focus, quote),
            FocusOrder::Queue { focus } => {
                self.focus_record_mut(id).queue.push(focus.clone());
                let title = self.focus_title(content, id, focus);
                self.event(id, false, format!("Next in the national plan: {title}."));
            }
            FocusOrder::Unqueue { focus } => {
                // Whatever builds on it has to leave the line too.
                self.focus_record_mut(id).queue.retain(|q| q != focus);
                self.focus_settle_queue(id);
                let title = self.focus_title(content, id, focus);
                self.event(id, false, format!("No longer in line: {title}."));
            }
            FocusOrder::Pause => {
                let day = self.day.units();
                if let Some(a) = self.nation_mut(id).agenda.take() {
                    let title = self.focus_title(content, id, &a.id);
                    self.focus_record_mut(id).paused.push(PausedFocus {
                        done: day.saturating_sub(a.started.units()),
                        days: a.ready.units() - a.started.units(),
                        focus: a.id,
                    });
                    self.event(id, false, format!("National focus laid aside: {title}."));
                }
            }
            FocusOrder::Abandon { focus } => {
                let n = self.nation_mut(id);
                n.agenda.take_if(|a| &a.id == focus);
                n.gain_prestige(-FOCUS_BROKEN_PRICE);
                self.focus_record_mut(id)
                    .paused
                    .retain(|p| &p.focus != focus);
                let title = self.focus_title(content, id, focus);
                self.event(id, false, format!("National focus abandoned: {title}."));
            }
            FocusOrder::Claim { focus } => self.focus_complete(content, id, focus),
            FocusOrder::Aim { aim, set } => self.state_target_apply(id, *aim, *set),
            FocusOrder::Street { answer } => self.street_apply(id, *answer),
            FocusOrder::Agree { focus, set } => self.contract_agree(content, id, focus, *set),
            FocusOrder::Answer { letter, answer } => {
                self.focus_answer(content, id, *letter, *answer);
            }
        }
    }
}
