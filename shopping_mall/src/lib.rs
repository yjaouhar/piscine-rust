use std::collections::HashMap;


#[inline]
fn coerce_map<V>(m: HashMap<impl Into<String>, V>) -> HashMap<String, V> {
    m.into_iter().map(|(k, v)| (k.into(), v)).collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mall {
    pub name: String,
    pub guards: HashMap<String, Guard>,
    pub floors: HashMap<String, Floor>,
}

impl Mall {
    pub fn new(
        name: impl Into<String>,
        guards: HashMap<impl Into<String>, Guard>,
        floors: HashMap<impl Into<String>, Floor>,
    ) -> Self {
        Self {
            name: name.into(),
            guards: coerce_map(guards),
            floors: coerce_map(floors),
        }
    }

    pub fn change_name(&mut self, new_name: impl Into<String>) {
        self.name = new_name.into();
    }

    pub fn hire_guard(&mut self, name: impl Into<String>, guard: Guard) {
        self.guards.insert(name.into(), guard);
    }

    pub fn fire_guard(&mut self, name: impl Into<String>) {
        self.guards.remove(&name.into());
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guard {
    pub age: u32,
    pub years_experience: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub stores: HashMap<String, Store>,
    pub size_limit: u64,
}

impl Floor {
    pub fn new(stores: HashMap<impl Into<String>, Store>, size_limit: u64) -> Self {
        Self {
            stores: coerce_map(stores),
            size_limit,
        }
    }

    pub fn replace_store(&mut self, store: impl Into<String>, with: Store) {
        self.stores.entry(store.into()).and_modify(|v| *v = with);
    }

    pub fn add_store(&mut self, name: impl Into<String>, store: Store) -> Result<(), ()> {
        let has_space = self.size_limit
            >= self.stores.values().map(|s| s.square_meters).sum::<u64>() + store.square_meters;

        if has_space {
            self.stores.insert(name.into(), store);
            Ok(())
        } else {
            Err(())
        }
    }

    pub fn remove_store(&mut self, name: impl Into<String>) {
        self.stores.remove(&name.into());
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub employees: HashMap<String, Employee>,
    pub square_meters: u64,
}

impl Store {
    pub fn new(employees: HashMap<impl Into<String>, Employee>, square_meters: u64) -> Self {
        Self {
            employees: coerce_map(employees),
            square_meters,
        }
    }

    pub fn hire_employee(&mut self, name: impl Into<String>, employee: Employee) {
        self.employees.insert(name.into(), employee);
    }

    pub fn fire_employee(&mut self, name: impl Into<String>) {
        self.employees.remove(&name.into());
    }

    pub fn expand(&mut self, by: u64) {
        self.square_meters += by;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Employee {
    pub age: u32,
    // The employee works from `working_hours.0` to `working_hours.1`
    pub working_hours: (u32, u32),
    pub salary: f64,
}

impl Employee {
    pub fn birthday(&mut self) {
        self.age += 1;
    }

    pub fn change_workload(&mut self, from: u32, to: u32) {
        self.working_hours = (from, to);
    }

    pub fn raise(&mut self, amount: f64) {
        self.salary += amount;
    }

    pub fn cut(&mut self, amount: f64) {
        self.salary -= amount;
    }
}
pub fn biggest_store(mall: &Mall) -> (&String, &Store) {
    let mut biggest: Option<(&String, &Store)> = None;

    for i in mall.floors.iter() {
        for (k, v) in &i.1.stores {
            match biggest {
                Some((_, s)) if v.square_meters > s.square_meters => {
                    biggest = Some((k, v));
                }
                None => {
                    biggest = Some((k, v));
                }
                _ => {}
            };
        }
    }

    biggest.unwrap()
}
pub fn highest_paid_employee(mall: &Mall) -> Vec<(&String, &Employee)> {
        let mut max_salary = 0.0;
    let mut highest_paid = Vec::new();

    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            for (name, employee) in &store.employees {
                if employee.salary > max_salary {
                    max_salary = employee.salary;
                    highest_paid.clear();
                    highest_paid.push((name, employee));
                } else if (employee.salary - max_salary).abs() < f64::EPSILON {
                    // salary == max_salary
                    highest_paid.push((name, employee));
                }
            }
        }
    }

    highest_paid
}

pub fn nbr_of_employees(mall: &Mall) -> usize {
 
    let mut count = mall.guards.len();

    for i in mall.floors.iter() {
        for (_, v) in &i.1.stores {
            count += v.employees.len();
        }
    }
  

    count
}

pub fn check_for_securities(mall: &mut Mall, arr: [(String, Guard); 10]) {
    let count = mall.floors.values().map(|f| f.size_limit).sum::<u64>() / 200;
    for (name, guard) in arr {
        mall.guards.insert(name, guard);
        if mall.guards.len() as u64 >= count {
            break;
        }
    }
    //
}

pub fn cut_or_raise(mall: &mut Mall) {

for floor in mall.floors.iter_mut() {
    for store in floor.1.stores.values_mut() {
        for employee in store.employees.values_mut() {
            let hours = employee.working_hours.1 - employee.working_hours.0;
            if hours >= 10 {
                employee.salary = ((employee.salary * 1.10) * 10_000.0).round() / 10_000.0;
            } else {
                employee.salary = ((employee.salary * 0.90) * 10_000.0).round() / 10_000.0;
            }
        }
    }
}

}
