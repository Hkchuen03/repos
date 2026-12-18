#[derive(Debug)]
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

fn wait_seconds(light: &TrafficLight) -> u32 {
    match light{
        TrafficLight::Red => 30,
        TrafficLight::Yellow => 3,
        TrafficLight::Green => 25,
    }
}

fn main() {
    let now = TrafficLight::Red;
    println!("The traffic light is {:?} now, need to wait for {} seconds", now , wait_seconds(&now));

    for light in [TrafficLight::Yellow, TrafficLight::Green] {
        println!("{:?} : {} seconds", light, wait_seconds(&light));
    }
}
