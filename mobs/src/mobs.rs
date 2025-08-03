pub mod boss;
pub mod member;

use std::collections::{HashMap, HashSet};

use crate::mobs::boss::Boss;
use crate::mobs::member::{Member, Role};

#[derive(Debug, PartialEq)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}

impl Mob {
    pub fn recruit(&mut self, info: (&str, u32)) {
        let (name, age) = info;
        self.members.insert(
            name.to_string(),
            Member {
                role: Role::Associate,
                age,
            },
        );
    }

    fn combat_score(&self) -> u32 {
        self.members.values().map(|m| match m.role {
            Role::Underboss => 4,
            Role::Caporegime => 3,
            Role::Soldier => 2,
            Role::Associate => 1,
        }).sum()
    }

    pub fn attack(&mut self, target: &mut Mob) {
        let self_score = self.combat_score();
        let target_score = target.combat_score();

        if self_score == target_score || self_score < target_score {
            self.remove_youngest_members();
        } else {
            target.remove_youngest_members();

            if target.members.is_empty() {
                self.cities.extend(target.cities.drain());
                self.wealth += target.wealth;
                target.wealth = 0;
            }
        }
    }

    fn remove_youngest_members(&mut self) {
        if self.members.is_empty() {
            return;
        }

        let youngest_age = self
            .members
            .values()
            .map(|m| m.age)
            .min()
            .unwrap();

        self.members
            .retain(|_, m| m.age != youngest_age);
    }

    pub fn steal(&mut self, target: &mut Mob, amount: u64) {
        let stolen = amount.min(target.wealth);
        target.wealth -= stolen;
        self.wealth += stolen;
    }

    pub fn conquer_city(&mut self, others: &[&Mob], city: String) {
        let already_taken = others.iter().any(|m| m.cities.contains(&city));
        if !already_taken {
            self.cities.insert(city);
        }
    }
}
