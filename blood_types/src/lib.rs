#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive( PartialEq, Eq, PartialOrd, Clone)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

use std::cmp::{Ord, Ordering};

use std::{str::FromStr, sync::atomic};

impl FromStr for Antigen {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "A" => Ok(Antigen::A),
            "B" => Ok(Antigen::B),
            "AB" => Ok(Antigen::AB),
            "O" => Ok(Antigen::O),
            _ => Err(()),
        }
    }
}

impl FromStr for RhFactor {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "+" => Ok(RhFactor::Positive),
            "-" => Ok(RhFactor::Negative),
            _ => Err(()),
        }
    }
}

impl Ord for BloodType {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.antigen.cmp(&other.antigen) {
            Ordering::Equal => self.rh_factor.cmp(&other.rh_factor),
            other_order => other_order,
        }
    }
}

impl FromStr for BloodType {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() <= 1 {
            return Err(());
        }
        let antigen = s[0..s.len() - 1].parse::<Antigen>()?;
        let rh_factor = s[s.len() - 1..].parse::<RhFactor>()?;
        Ok(Self {
            antigen: antigen,
            rh_factor: rh_factor,
        })
    }
}

use std::fmt::{self, Debug, Formatter};

impl Debug for BloodType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}{}",self.antigen , match self.rh_factor { RhFactor::Negative => "-" , _=> "+"}) 
    }
}

impl BloodType {
    pub fn can_receive_from(&self, other: &Self) -> bool {
        self.donors().contains(other)
    }

    pub fn donors(&self) -> Vec<Self> {
        let mut arr = Vec::new();

        if self.rh_factor == RhFactor::Negative {
            arr = match self.antigen {
                Antigen::A => [
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Negative,
                    },
                ]
                .to_vec(),
                Antigen::B => [
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Negative,
                    },
                ]
                .to_vec(),
                Antigen::AB => [
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Negative,
                    },
                ]
                .to_vec(),
                _ => [BloodType {
                    antigen: Antigen::O,
                    rh_factor: RhFactor::Negative,
                }]
                .to_vec(),
            }
        } else {
            arr = match self.antigen {
                Antigen::A => [
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Negative,
                    },
                ]
                .to_vec(),
                Antigen::B => [
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Negative,
                    },
                ]
                .to_vec(),
                Antigen::AB => [
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Negative,
                    },
                ]
                .to_vec(),
                _ => [
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Negative,
                    },
                ]
                .to_vec(),
            };
        }

        arr
    }

    pub fn recipients(&self) -> Vec<BloodType> {
        let mut arr = Vec::new();

        if self.rh_factor == RhFactor::Negative {
            arr = match self.antigen {
                Antigen::A => [
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Positive,
                    },
                ]
                .to_vec(),
                Antigen::B => [
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Positive,
                    },
                ]
                .to_vec(),
                Antigen::AB => [
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Positive,
                    },
                ]
                .to_vec(),
                _ => [
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Negative,
                    },
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Positive,
                    },
                ]
                .to_vec(),
            }
        } else {
            arr = match self.antigen {
                Antigen::A => [
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Positive,
                    },
                ]
                .to_vec(),
                Antigen::B => [
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Positive,
                    },
                ]
                .to_vec(),
                Antigen::AB => [BloodType {
                    antigen: Antigen::AB,
                    rh_factor: RhFactor::Positive,
                }]
                .to_vec(),
                _ => [
                    BloodType {
                        antigen: Antigen::O,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::A,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::B,
                        rh_factor: RhFactor::Positive,
                    },
                    BloodType {
                        antigen: Antigen::AB,
                        rh_factor: RhFactor::Positive,
                    },
                ]
                .to_vec(),
            };
        }

        arr
    }
}
