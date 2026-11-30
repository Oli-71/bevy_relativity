use bevy::math::ops::{tanh, atanh, asinh, sqrt};
use std::ops::Range;

fn gamma(v: f32, c: f32) -> f32 {
    1. / sqrt(1. - (v * v) / (c * c))
}

fn rapidity(v: f32, c: f32) -> f32 {
    atanh(v / c)
}

// Spiegelt v am Bezugssystem v_ref (gleiche Relativgeschwindigkeit, umgekehrte Richtung)
fn mirror_speed(v: f32, v_ref: f32, c: f32) -> f32 {
    c * tanh(2. * rapidity(v_ref, c) - rapidity(v, c))
}

// Zeit (Ruhesystem), bis a die Geschwindigkeit v0 auf v1 gebracht hat
fn time_to_speed(a: f32, v0: f32, v1: f32, c: f32) -> f32 {
    (gamma(v1, c) * v1 - gamma(v0, c) * v0) / a
}

// Dauer im Ruhesystem für einen Glide mit Geschwindigkeit v,
// der im Erdsystem t_earth dauern soll
fn glide_time_for_earth_duration(t_earth: f32, v: f32, v_earth: f32, c: f32) -> f32 {
    t_earth / (gamma(v_earth, c) * (1. - v * v_earth / (c * c)))
}

pub struct SpaceTime {
    pub x: f32,
    pub t: f32,
}

// Spacetime p -> p' (v in x direction)
fn lorentz_transform(point: SpaceTime, v: f32, c: f32) -> SpaceTime {
    let g = gamma(v, c);
    SpaceTime {
        x: g * (point.x - v * point.t),
        t: g * (point.t - (v * point.x) / (c * c)),
    }
}

// Spacetime p' -> p (v in x direction)
fn inverse_lorentz_transform(point: SpaceTime, v: f32, c: f32) -> SpaceTime {
    let g = gamma(v, c);
    SpaceTime {
        x: g * (point.x + v * point.t),
        t: g * (point.t + (v * point.x) / (c * c)),
    }
}

// Intersection of Earth's Simultaneity line with spaceship's time axis
// t_phase is time in current flight phase with a = const, v0 is speed at t_phase = 0
fn tau_phase(t_phase: f32, a: f32, v0: f32, c: f32) -> f32 {
    if a == 0. {
        return t_phase / gamma(v0, c);
    }
    c / a * (asinh(a * t_phase / c + gamma(v0, c) * v0 / c) - rapidity(v0, c))
}

// Intersection of spaceship's Simultaneity line with Earth's time axis
// t,x is current spacetime; v is current speed; v_earth is (constant) speed of Earth
fn time_earth(t: f32, x: f32, v: f32, v_earth: f32, c: f32) -> f32 {
    (t - (v * x / (c * c))) / (1.0 - (v * v_earth / (c * c)))
}

// t_phase is time in current flight phase with a = const; v0 and x0 are speed and place at t_phase = 0
fn space_abs_and_velocity_phase(t_phase: f32, a: f32, v0: f32, x0: f32, c: f32) -> (f32, f32) {
    if a == 0. {
        return (x0 + v0 * t_phase, v0);
    }
    let g0 = gamma(v0, c);
    let r = sqrt(g0 * g0 + 2. * g0 * v0 * a * t_phase / (c * c) + (a * t_phase / c) * (a * t_phase / c));
    (x0 + c * c / a * (r - g0), (g0 * v0 + a * t_phase) / r)
}

// Flight phase with constant speed
struct FlightPhaseGlide {
    limit_time: f32,
}

// Flight phase with constant acceleration (in the spaceships system)
struct FlightPhaseAcceleration {
    a: f32,
    speed_min: f32,
    speed_max: f32,
}

// all types of flight phases
enum FlightPhase {
    Glide(FlightPhaseGlide),
    Acceleration(FlightPhaseAcceleration),
}

// sequence of flight phases
#[derive(Default)]
pub struct Flight {
    // current state of flight
    //////////////////////
    /// phase values
    t_phase: f32, // time; will be reset for every new phase
    tau_phase: f32, // time in spaceship will be reset for every new phase
    t_phase_end: f32,

    /// start values of current phase
    t0: f32,
    tau0: f32,
    x0: f32,
    v0: f32,
    
    // time on Earth as observed from space ship
    t_earth: f32,

    // current absolute values of spaceship (relative to Rest)
    x: f32,
    v: f32,
    
    // current absolute values
    a: f32,
    v_earth: f32, // constant

    flight_phases: Vec<FlightPhase>, 
    cur_phase: usize, // current index of flight_phases
}

impl Flight {
    // speed of light
    pub fn c() -> f32 {
        1.
    }

    // create a flight of earth
    pub fn new() -> Self {
        let speed_earth = 0.1;
        let mut flight = Self {
            t_phase: 0.,
            tau_phase: 0.,
            t_phase_end: 0.,

            t0: 0.,
            tau0: 0.,
            x0: 0.,
            v0: speed_earth,
    
            t_earth: 0.,
            x: 0.,
            v: speed_earth,
    
            a: 0.,
            v_earth: speed_earth,
            flight_phases: vec![ // sequence of flight phases
                FlightPhase::Glide(FlightPhaseGlide { // flight with earth speed
                    limit_time: 60., // duration of flight
                }),
            ],
            cur_phase: 0,
        };
        flight.init_phase();
        flight
    }

    // create a flight to a star
    pub fn new_star_flight() -> Self {
        let mut flight = Flight::new();
        let a = 0.06; // value of positive and negative acceleration (in reality it could be 9.81m/s²)
        let speed_max = 0.6; // maximum speed of spaceship relative to rest
        let c = Flight::c();
        let speed_back = mirror_speed(speed_max, flight.v_earth, c);
        
        // glide time between two accelerated phases
        let glide_time_earth: f32 = 3.; // Dauer des Max-Speed-Glides im Erdsystem
        let glide_out  = glide_time_for_earth_duration(glide_time_earth, speed_max,  flight.v_earth, c);
        let glide_back = glide_time_for_earth_duration(glide_time_earth, speed_back, flight.v_earth, c);
        
        let phases = vec![ // sequence of flight phases
            FlightPhase::Acceleration(FlightPhaseAcceleration { // start on earth, accelerate
                a,
                speed_min: -Flight::c(),
                speed_max,
            }),
            FlightPhase::Glide(FlightPhaseGlide { // flight with max speed
                limit_time: glide_out,
            }),
            FlightPhase::Acceleration(FlightPhaseAcceleration { // slow down
                a: -a,
                speed_min: flight.v_earth,
                speed_max: Flight::c(),
            }),
            FlightPhase::Glide(FlightPhaseGlide { // flight with earth speed
                limit_time: glide_time_earth,
            }),
            FlightPhase::Acceleration(FlightPhaseAcceleration { // start on star, - accelerate
                a: -a,
                speed_min: speed_back,
                speed_max: Flight::c(), 
            }),
            FlightPhase::Glide(FlightPhaseGlide { // flight with speed_back
                limit_time: glide_back,
            }),
            FlightPhase::Acceleration(FlightPhaseAcceleration { // slow down
                a,
                speed_min: -Flight::c(),
                speed_max: flight.v_earth,
            }),
        ];
        flight.flight_phases = phases;
        flight.init_phase();
        flight
    }

    // init phase specific values (start values) for cur_phase; 
    // false if there is no current phase ny more (cur_phase index is to high)
    fn init_phase(&mut self) -> bool {
        if self.cur_phase >= self.flight_phases.len() {
            return false;
        }
        match &self.flight_phases[self.cur_phase] {
            FlightPhase::Glide(_glide) => {
                self.a = 0.;
            }
            FlightPhase::Acceleration(accel) => {
                self.a = accel.a;
            }
        }
        // update init values for the just beginning phase
        self.t0 += self.t_phase; 
        self.t_phase = 0.0;
        self.tau0 += self.tau_phase;
        self.tau_phase = 0.0;
        self.x0 = self.x;
        self.v0 = self.v;
        self.t_phase_end = match &self.flight_phases[self.cur_phase] {
            FlightPhase::Glide(g) => g.limit_time,
            FlightPhase::Acceleration(acc) => {
                let target = if acc.a > 0. { acc.speed_max } else { acc.speed_min };
                time_to_speed(acc.a, self.v0, target, Flight::c()).max(0.)
            }
        };
        true // current phase can begin
    }

    // jump to next phase if possible; 
    // set flight data accordantly; 
    // false if we finished the last phase
    fn next_phase(&mut self) -> bool {
        self.cur_phase += 1;
        self.init_phase()
    }
 
    // check limits of phases and switch to next phase if needed
    // true if last phase is finished 
    fn flight_limit_reached(&mut self) -> bool {
        if self.cur_phase >= self.flight_phases.len() {
        return true;
        }
        if self.t_phase < self.t_phase_end {
            return false;
        }
        !self.next_phase()
    }

    // trigger a clock-tick of rest system; 
    // false if flight has finished
    pub fn tick_t(&mut self) -> bool {
        if self.flight_limit_reached() {
            return false;
        }

        let dt = 0.5_f32.min(self.t_phase_end - self.t_phase);
        self.t_phase = (self.t_phase + dt).min(self.t_phase_end);

        (self.x, self.v) = space_abs_and_velocity_phase(
            self.t_phase, 
            self.a, 
            self.v0, 
            self.x0, 
            Flight::c());
        self.tau_phase = tau_phase(
            self.t_phase,
            self.a,
            self.v0,
            Flight::c());
        self.t_earth = time_earth(
            self.t0 + self.t_phase,
            self.x, 
            self.v, 
            self.v_earth, 
            Flight::c());

        true
    }

    // report status
    pub fn space_time(&self) -> SpaceTime {
        SpaceTime {
            x: self.x,
            t: self.t0 + self.t_phase,
        }
    }
    pub fn space_time_earth(&self) -> SpaceTime {
        let p = SpaceTime {
            x: self.x,
            t: self.t0 + self.t_phase,
        };
        lorentz_transform(p, self.v_earth, Flight::c())
    }
    pub fn phase_number(&self) -> usize {
        self.cur_phase
    }
    pub fn tau(&self) -> f32 {
        self.tau0 + self.tau_phase
    }
    pub fn time_earth(&self) -> f32 {
        self.t_earth
    }
    pub fn phase_data(&self) -> (f32,f32,f32,f32) {
        (self.t_phase, self.a, self.v0 ,self.tau_phase)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flight_test() {
        let mut flight = Flight::new();
        while flight.tick_t() {
            println!("x={} t={} v={} a={}", flight.x, flight.t0 + flight.t_phase, flight.v, flight.a);
        }
        flight.tick_t();
    }

    #[test]
    fn star_flight_returns_to_earth() {
        let mut flight = Flight::new_star_flight();
        while flight.tick_t() {}
        assert!(flight.space_time_earth().x.abs() < 1e-3);
    }
}
