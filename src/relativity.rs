use bevy::math::ops::{atanh, asinh, sqrt};
use std::ops::Range;

fn gamma(v: f32, c: f32) -> f32 {
    1. / sqrt(1. - (v * v) / (c * c))
}

fn rapidity(v: f32, c: f32) -> f32 {
    atanh(v / c)
}

pub struct SpaceTime {
    pub x: f32,
    pub t: f32,
}

fn lorentz_transform(point: SpaceTime, v: f32, c: f32) -> SpaceTime {
    let g = gamma(v, c);
    SpaceTime {
        x: g * (point.x - v * point.t),
        t: g * (point.t - (v * point.x) / (c * c)),
    }
}

fn inverse_lorentz_transform(point: SpaceTime, v: f32, c: f32) -> SpaceTime {
    let g = gamma(v, c);
    SpaceTime {
        x: g * (point.x + v * point.t),
        t: g * (point.t + (v * point.x) / (c * c)),
    }
}

// Intersection of Earth's Simultaneity line with spaceship's time axis
fn tau(t_phase: f32, a: f32, v0: f32, c: f32) -> f32 {
    if a == 0. {
        return t_phase / gamma(v0, c);
    }
    c / a * (asinh(a * t_phase / c + gamma(v0, c) * v0 / c) - rapidity(v0, c))
}

// Intersection of spaceship's Simultaneity line with Earth's time axis
fn time_earth(t: f32, x: f32, v: f32, v_earth: f32, c: f32) -> f32 {
    (t - (v * x / (c * c))) / (1.0 - (v * v_earth / (c * c)))
}

fn space_velocity(t_phase: f32, a: f32, v0: f32, x0: f32, c: f32) -> (f32, f32) {
    if a == 0. {
        return (x0 + v0 * t_phase, v0);
    }
    let g0 = gamma(v0, c);
    let r = sqrt(g0 * g0 + 2. * g0 * v0 * a * t_phase / (c * c) + (a * t_phase / c) * (a * t_phase / c));
    (x0 + c * c / a * (r - g0), (g0 * v0 + a * t_phase) / r)
}

struct FlightPhaseGlide {
    limit_time: f32,
}

struct FlightPhaseAcceleration {
    a: f32,
    speed_min: f32,
    speed_max: f32,
}

enum FlightPhase {
    Glide(FlightPhaseGlide),
    Acceleration(FlightPhaseAcceleration),
}

#[derive(Default)]
pub struct Flight {
    t_phase: f32,
    tau_phase: f32,

    t0: f32,
    tau0: f32,
    x0: f32,
    v0: f32,
    
    t_earth: f32,
    x: f32,
    v: f32,
    
    a: f32,
    v_earth: f32,
    flight_phases: Vec<FlightPhase>,
    cur_phase: usize,
}

impl Flight {
    pub fn new() -> Self {
        let c = 1.;
        let a = 0.06;
        let speed_max = 0.6;
        let speed_earth = 0.;
        let glide_time: f32 = 3.;
        let phases = vec![
            FlightPhase::Acceleration(FlightPhaseAcceleration {
                a,
                speed_min: -c,
                speed_max,
            }),
            FlightPhase::Glide(FlightPhaseGlide {
                limit_time: glide_time,
            }),
            FlightPhase::Acceleration(FlightPhaseAcceleration {
                a: -a,
                speed_min: 0.,
                speed_max: c,
            }),
            FlightPhase::Glide(FlightPhaseGlide {
                limit_time: glide_time,
            }),
            FlightPhase::Acceleration(FlightPhaseAcceleration {
                a: -a,
                speed_min: -speed_max,
                speed_max: c, 
            }),
            FlightPhase::Glide(FlightPhaseGlide {
                limit_time: glide_time,
            }),
            FlightPhase::Acceleration(FlightPhaseAcceleration {
                a,
                speed_min: -c,
                speed_max: 0.,
            }),
        ];
        let mut f = Self {
            t_phase: 0.,
            tau_phase: 0.,

            t0: 0.,
            tau0: 0.,
            x0: 0.,
            v0: 0.,
    
            t_earth: 0.,
            x: 0.,
            v: 0.,
    
            a: 0.,
            v_earth: 0.,
            flight_phases: phases,
            cur_phase: 0,
        };
        f.init_phase();
        f
    }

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
        // update init values for next phase
        self.t0 += self.t_phase; 
        self.t_phase = 0.0;
        self.tau0 += self.tau_phase;
        self.tau_phase = 0.0;
        self.x0 = self.x;
        self.v0 = self.v;
        true
    }

    // jump to next phase if possible; set flight data accordantly
    fn next_phase(&mut self) -> bool {
        self.cur_phase += 1;
        self.init_phase()
    }
 
    fn flight_limit_reached(&mut self) -> bool {
        if self.cur_phase >= self.flight_phases.len() {
            return true;
        }
        
        match &self.flight_phases[self.cur_phase] {
            FlightPhase::Glide(glide) => {
                if self.t_phase < glide.limit_time {
                    return false;
                }
            }
            FlightPhase::Acceleration(accel) => {
                if self.a == 0. {
                    panic!("FlightPhase::Acceleration with zero acceleration.")
                }
                if self.v >= accel.speed_min && self.v <= accel.speed_max {
                    return false;
                }
            }
        }
        !self.next_phase()
    }

    // trigger a clock tick; returns false if flight has finished
    pub fn tick(&mut self) -> bool {
        let c = 1.0; //light speed
        if self.flight_limit_reached() {
            return false;
        }
        let dt = 0.5;
        self.t_phase += dt;

        (self.x, self.v) = space_velocity(
            self.t_phase, 
            self.a, 
            self.v0, 
            self.x0, 
            c);
        self.tau_phase = tau(
            self.t_phase,
            self.a,
            self.v0,
            c);
        self.t_earth = time_earth(
            self.t0 + self.t_phase,
            self.x, 
            self.v, 
            self.v_earth, 
            c);

        true
    }

    pub fn space_time(&self) -> SpaceTime {
        SpaceTime {
            x: self.x,
            t: self.t0 + self.t_phase,
        }
    }
    pub fn phase_number(&self) -> usize {
        self.cur_phase
    }
    pub fn tau(&self) -> f32 {
        self.tau0 + self.tau_phase
    }
    pub fn time_Earth(&self) -> f32 {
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
    fn flight_test_accelerated() {
        let mut flight = Flight::new();
        while flight.tick() {
            println!("x={} t={} v={} a={}", flight.x, flight.t0 + flight.t_phase, flight.v, flight.a);
        }
        flight.tick();
    }
}
