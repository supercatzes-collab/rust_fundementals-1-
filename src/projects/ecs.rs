use std::collections::{HashMap};
use rand::Rng;


pub fn ecs() {
    let mut incentive: HashMap<u32, Incentive> = HashMap::new();
    let mut capability: HashMap<u32, Capability> = HashMap::new();
    let mut wealth: HashMap<u32, Wealth> = HashMap::new();

    incentive.insert(1, Incentive {value: 20.0});
    incentive.insert(2, Incentive {value: 10.0});
    incentive.insert(3, Incentive {value: 5.0});
    incentive.insert(4, Incentive {value: 1.0});

    capability.insert(1, Capability { value: 8.0});
    capability.insert(2, Capability { value: 15.0});
    capability.insert(3, Capability { value: 9.0});
    capability.insert(4, Capability { value: 20.0});
    
    wealth.insert(1, Wealth { value: 10.0});
    wealth.insert(2, Wealth { value: 5.0});
    wealth.insert(3, Wealth { value: 5.0});
    //wealth.insert(4, Wealth { value: 0});

    work(&mut incentive, &mut capability, &mut wealth); 
    build(&mut incentive, &mut wealth);
    invest(&mut wealth, &mut capability);
}   

fn work(incentives: &mut HashMap<u32, Incentive>, capability: &mut HashMap<u32, Capability>, wealth: &mut HashMap<u32, Wealth>) {
    println!("--- Work Phase ---");
    for (id, incen) in incentives.iter() {
        if let Some(capa) = capability.get(id) {
            let labour = (incen.value as f32 * 0.005) * capa.value as f32;
            if let Some(weal) = wealth.get_mut(id) {
                weal.value += labour * capa.value as f32;
                println!("Person{} | wealth: {:?} | incentive: {:?} | capability: {:?}", id, weal, incen, capa);
            }
        }
    }
}

fn build(incentives: &mut HashMap<u32, Incentive>, wealth: &mut HashMap<u32, Wealth>) {
    println!("--- Build Phase ---");
    for (id, incen) in incentives.iter_mut() {
        if let Some(weal) = wealth.get(id) {
            incen.value += weal.value - 5.0;
            println!("Person{} | wealth: {:?} | new_incentive: {:?}", id, weal, incen);
        }
    }
}

fn invest(wealth: &mut HashMap<u32, Wealth>, capability: &mut HashMap<u32, Capability>) {
    println!("--- Invest Phase ---");
    for (id, weal) in wealth.iter_mut() {
        if let Some(capa) = capability.get_mut(id) {
            let n = rand::thread_rng().gen_range(0.0..=100.0);
            capa.value += weal.value * n;
            println!("Person{} | wealth: {:?} | new_capability: {:?}", id, weal, capa);
        }
    }
}

#[derive(Default, Debug)]
struct Incentive {
    value: f32,
}

#[derive(Default, Debug)]
struct Capability { 
    value: f32,
}

#[derive(Default, Debug)]
struct Wealth {
    value: f32,
}
