use bevy::math::ops::{sinh, tanh, atanh, asinh, sqrt};

use crate::relativity::FlightPhase::Glide;

fn gamma(v: f32, c: f32) -> f32 {
    1. / sqrt(1. - (v * v) / (c * c))
}

fn rapidity(v: f32, c: f32) -> f32 {
    atanh(v / c)
}

// Mirrors v across the v_ref reference frame (same relative velocity, opposite direction)
fn mirror_speed(v: f32, v_ref: f32, c: f32) -> f32 {
    c * tanh(2. * rapidity(v_ref, c) - rapidity(v, c))
}

// Time (in the rest frame) until a has accelerated from v0 to v1
fn time_to_speed(a: f32, v0: f32, v1: f32, c: f32) -> f32 {
    (gamma(v1, c) * v1 - gamma(v0, c) * v0) / a
}

// Duration in the inertial frame of reference for a glide with velocity v 
// that is to last t_earth in the Earth-centered frame
fn glide_time_for_earth_duration(t_earth: f32, v: f32, v_earth: f32, c: f32) -> f32 {
    t_earth / (gamma(v_earth, c) * (1. - v * v_earth / (c * c)))
}

// Velocity v (measured in the inertial reference frame) relative to a system moving at v_ref
fn relative_speed(v: f32, v_ref: f32, c: f32) -> f32 {
    (v - v_ref) / (1. - v * v_ref / (c * c))
}

// Inverse function of tau_phase: time (in the system in which v0 was measured)
// since the start of the phase, when the ship's proper time tau has elapsed
fn t_phase_from_tau(tau: f32, a: f32, v0: f32, c: f32) -> f32 {
    if a == 0. {
        return tau * gamma(v0, c);
    }
    c / a * (sinh(a * tau / c + rapidity(v0, c)) - gamma(v0, c) * v0 / c)
}

// Space time coordinate
#[derive(Clone, Copy)]
pub struct SpaceTime {
    pub x: f32,
    pub t: f32,
}

// Space time p -> p' (v in x direction)
pub fn lorentz_transform(point: SpaceTime, v: f32, c: f32) -> SpaceTime {
    let g = gamma(v, c);
    SpaceTime {
        x: g * (point.x - v * point.t),
        t: g * (point.t - (v * point.x) / (c * c)),
    }
}

// Space time p' -> p (v in x direction)
pub fn inverse_lorentz_transform(point: SpaceTime, v: f32, c: f32) -> SpaceTime {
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
    let time_earth_in_rest_system = (t - (v * x / (c * c))) / (1.0 - (v * v_earth / (c * c)));
    time_earth_in_rest_system / gamma (v_earth, c)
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

fn star_distance(a: f32, speed_max: f32, glide_time: f32, v_earth: f32, c: f32) -> f32 {
    let u = relative_speed(speed_max, v_earth, c);
    2. * c * c / a * (gamma(u, c) - 1.) + u * glide_time
}

// Flight phase with constant speed
struct FlightPhaseGlide {
    limit_time: f32,
    rotate_spaceship: bool,
}

// Flight phase with constant acceleration (in the spaceships system)
struct FlightPhaseAcceleration {
    a: f32,
    speed_target: f32,
}

// all types of flight phases
enum FlightPhase {
    Glide(FlightPhaseGlide),
    Acceleration(FlightPhaseAcceleration),
}

// Flight clock ticks are based on local time of Spaceship/Earth/Rest system
#[derive(Clone,Copy,Default,PartialEq)]
pub enum TickMode {
    #[default] Rest,
    Earth,
    Spaceship,
}

// sequence of flight phases
#[derive(Default)]
pub struct Flight {
    // current state of flight
    //////////////////////

    /// clock ticks are interpreted as clocks in local systems
    tick_mode: TickMode, // constant
    
    // phase values
    /// time in rest system; will be reset for every new phase
    t_phase: f32, 
    /// time in spaceship will be reset for every new phase
    tau_phase: f32, 
    t_phase_end: f32,

    // start values of current phase
    t0: f32, 
    tau0: f32,
    x0: f32,
    v0: f32,
    
    /// time on Earth as observed from space ship
    t_earth: f32,

    /// current absolute values of space ship (in rest system)
    x: f32,
    v: f32,
    // we don't store t because t = t0 + t_phase
    
    // current absolute values
    a: f32,
    /// constant, relative to rest
    v_earth: f32, 
    /// constant, distance Earth-Star, Star has same v_earth
    dist_star: f32, 

    flight_phases: Vec<FlightPhase>, /// constant
    /// current index of flight_phases
    cur_phase: usize, 
}

impl Flight {
    /// speed of light
    pub fn c() -> f32 {
        1.0
    }

    /// create a flight of earth
    pub fn new(tick_mode: TickMode) -> Self {
        let speed_earth = 0.1;
        let mut flight = Self {
            tick_mode,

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
            dist_star: 0.,

            flight_phases: vec![ // sequence of flight phases
                FlightPhase::Glide(FlightPhaseGlide { // flight with earth speed
                    limit_time: 60., // duration of flight
                    rotate_spaceship: false,
                }),
            ],
            cur_phase: 0,
        };
        flight.init_phase();
        flight
    }

    /// create a flight to a star, compose it of phases with const acceleration
    pub fn new_star_flight(tick_mode: TickMode) -> Self {
        Self::new_star_flight_with(tick_mode, 0.06, 0.9, 3.)
    }
    /// create a flight to a star, with flight parameters
    fn new_star_flight_with(tick_mode: TickMode, a: f32, speed_max: f32, glide_time: f32) -> Self {
        let mut flight = Flight::new(tick_mode);

        let c = Flight::c();
        flight.dist_star = star_distance(a, speed_max, glide_time, flight.v_earth, c);
        let speed_back = mirror_speed(speed_max, flight.v_earth, c);
        
        // glide time between two accelerated phases
        let glide_out  = glide_time_for_earth_duration(glide_time, speed_max,  flight.v_earth, c);
        let glide_back = glide_time_for_earth_duration(glide_time, speed_back, flight.v_earth, c);
        
        let phases = vec![ // sequence of flight phases
            FlightPhase::Acceleration(FlightPhaseAcceleration { // start on earth, accelerate
                a,
                speed_target: speed_max,
            }),
            FlightPhase::Glide(FlightPhaseGlide { // flight with max speed
                limit_time: glide_out,
                rotate_spaceship: true,
            }),
            FlightPhase::Acceleration(FlightPhaseAcceleration { // slow down
                a: -a,
                speed_target: flight.v_earth,
            }),
            FlightPhase::Glide(FlightPhaseGlide { // flight with earth speed
                limit_time: glide_time,
                rotate_spaceship: false,
            }),
            FlightPhase::Acceleration(FlightPhaseAcceleration { // start on star, accelerate
                a: -a,
                speed_target: speed_back, 
            }),
            FlightPhase::Glide(FlightPhaseGlide { // flight with speed_back
                limit_time: glide_back,
                rotate_spaceship: true,
            }),
            FlightPhase::Acceleration(FlightPhaseAcceleration { // slow down
                a,
                speed_target: flight.v_earth,
            }),
        ];
        flight.flight_phases = phases;
        flight.init_phase();

        flight
    }

    /// init phase specific values (start values) for cur_phase; 
    /// false if there is no current phase any more (cur_phase index is to high)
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
                let t = time_to_speed(acc.a, self.v0, acc.speed_target, Flight::c());
                debug_assert!(t > -1e-3, "acceleration points away from its target speed");
                t.max(0.)
            }
        };
        true // current phase can begin
    }

    /// jump to next phase if possible; 
    /// set flight data accordantly; 
    /// false if we finished the last phase
    fn next_phase(&mut self) -> bool {
        self.cur_phase += 1;
        self.init_phase()
    }
 
    /// check limits of phases and switch to next phase if needed
    /// true if last phase is finished 
    fn flight_limit_reached(&mut self) -> bool {
        if self.cur_phase >= self.flight_phases.len() {
            return true;
        }

        if self.t_phase < self.t_phase_end {
            return false;
        }
        
        !self.next_phase()
    }

    /// Calculate the state at rest system time t_phase (since the start of the phase)
    fn advance_to(&mut self, t_phase: f32) {
        let c = Flight::c();
        self.t_phase = t_phase;
        (self.x, self.v) = space_abs_and_velocity_phase(self.t_phase, self.a, self.v0, self.x0, c);
        self.tau_phase = tau_phase(self.t_phase, self.a, self.v0, c);
        self.t_earth = time_earth(self.t0 + self.t_phase, self.x, self.v, self.v_earth, c);
    }

    /// Advance to the ship's own time tau_target (since the start of the phase), 
    /// but no further than the end of the phase
    fn advance_to_tau(&mut self, tau_target: f32) {
        let c = Flight::c();
        let tau_end = tau_phase(self.t_phase_end, self.a, self.v0, c);
        let t = if tau_target >= tau_end {
            self.t_phase_end // exactly at the end of the phase, without rounding errors in the forward and inverse transforms
        } else {
            t_phase_from_tau(tau_target, self.a, self.v0, c)
        };
        self.advance_to(t);
    }

    //////////////////////////////////////
    // clock-tick in different systems 
    // false if flight has finished
    //////////////////////////////////////

    /// Tick in rest system
    fn tick_rest(&mut self, dt: f32) -> bool {
        if self.flight_limit_reached() {
            return false;
        }
        self.advance_to((self.t_phase + dt).min(self.t_phase_end));
        true
    }

    /// Tick in spaceship (time in spaceship)
    fn tick_spaceship(&mut self, dtau: f32) -> bool {
        if self.flight_limit_reached() {
            return false;
        }
        self.advance_to_tau(self.tau_phase + dtau);
        true
    }

    /// Tick on Earth (time in Earth system)
    fn tick_earth(&mut self, dt_earth: f32) -> bool {
        if self.flight_limit_reached() {
            return false;
        }
        let c = Flight::c();
        // Ship speed at the start of the phase, measured in the Earth reference frame
        let v0_e = relative_speed(self.v0, self.v_earth, c);
        // Earth time that has elapsed since the beginning of the phase
        let t_e_now = t_phase_from_tau(self.tau_phase, self.a, v0_e, c);
        // corresponding ship's local time after the tick
        let tau_target = tau_phase(t_e_now + dt_earth, self.a, v0_e, c);
        self.advance_to_tau(tau_target);
        true
    }

    /// Tick of a local clock. Clock's system depends on tick_mode 
    pub fn tick(&mut self, delta_time: f32) -> bool {
        match self.tick_mode {
            TickMode::Rest => {self.tick_rest(delta_time)},
            TickMode::Spaceship => {self.tick_spaceship(delta_time)},
            TickMode::Earth => {self.tick_earth(delta_time)},
        }
    }

    ////////////////////////////////////
    // report status
    ////////////////////////////////////
    
    /// System where the clock ticks
    pub fn tick_mode(&self) -> TickMode {
        self.tick_mode
    }
    
    /// current spaceship [rest system]
    pub fn space_time_ship(&self) -> SpaceTime {
        SpaceTime {
            x: self.x,
            t: self.t0 + self.t_phase,
        }
    }

    /// local time in spaceship
    pub fn tau_spaceship(&self) -> f32 {
        self.tau0 + self.tau_phase
    }

    /// current rest [rest system]
    pub fn space_time_rest(&self) -> SpaceTime {
        SpaceTime {
            x: 0.0,
            t: self.t0 + self.t_phase,
        }
    }
    
    /// earth - as seen currently seen from ship [rest system]
    fn space_time_earth_from_ship(&self) -> SpaceTime {
        let p = SpaceTime{x:0., t: self.t_earth};
        inverse_lorentz_transform(p, self.v_earth, Flight::c())
    }
    
    /// earth at it's time seeing the current ship [rest system]
    fn space_time_earth_seeing_ship(&self) -> SpaceTime {
        let c = Flight::c();
        let ship = SpaceTime { x: self.x, t: self.t0 + self.t_phase };
        let t_prime = lorentz_transform(ship, self.v_earth, c).t;
        inverse_lorentz_transform(SpaceTime { x: 0., t: t_prime }, self.v_earth, c)
    }

    /// earth [rest system]
    pub fn space_time_earth(&self) -> SpaceTime {
        let c = Flight::c();
        match self.tick_mode {
            TickMode::Earth => self.space_time_earth_seeing_ship(),
            TickMode::Spaceship => self.space_time_earth_from_ship(),
            TickMode::Rest => {
                let t = self.t0 + self.t_phase;
                SpaceTime { x: self.v_earth * t, t }
            },
        }
    }

    /// local time on earth
    pub fn tau_earth(&self) -> f32 {
        inverse_lorentz_transform(self.space_time_earth(), self.v_earth, Flight::c()).t
    }

    /// star - as seen currently seen from ship [rest system]
    fn space_time_star_from_ship(&self) -> SpaceTime {
        let ste = self.space_time_earth_from_ship();
        let sts = self.space_time_ship();

        let d = self.dist_star;
        let v = self.v_earth;

        let dx = sts.x-ste.x;
        if dx.abs() < 0.001 { //distance earth spaceship is very small
            return self.space_time_star_from_earth();
        }
        let dt = sts.t-ste.t;


        let n = dx-v*dt;
        let mix = sts.x*ste.t - ste.x*sts.t;
        let x = (d*dx + v*mix)/n;
        let t = (mix + d*dt)/n;

        SpaceTime { x, t }
    }

    /// star - as seen currently seen from earth [rest system]
    fn space_time_star_from_earth(&self) -> SpaceTime {
        let c = Flight::c();
        let t_prime = lorentz_transform(self.space_time_earth(), self.v_earth, c).t;
        inverse_lorentz_transform(SpaceTime { x: self.dist_star, t: t_prime }, self.v_earth, c)
    }

    /// target star [rest system]
    pub fn space_time_star(&self) -> SpaceTime {
        let c = Flight::c();
        match self.tick_mode {
            TickMode::Earth => self.space_time_star_from_earth(),
            TickMode::Spaceship => self.space_time_star_from_ship(),
            TickMode::Rest => {
                let t = self.t0 + self.t_phase;
                SpaceTime { x: self.dist_star + self.v_earth * t, t }
            },
        }
    }

    /// local time on earth
    pub fn tau_star(&self) -> f32 {
        inverse_lorentz_transform(self.space_time_star(), self.v_earth, Flight::c()).t
    }

    /// speed of earth relative to rest
    pub fn v_earth(&self) -> f32 {
        self.v_earth
    }
    /// scale x of observed object by length_contraction_factor
    pub fn length_contraction_factor(&self) -> f32 {
        let c = Flight::c();
        let g = gamma(relative_speed(self.v, self.v_earth, c), c);
        1./g
    }
    /// current speed of spaceship relative to rest
    pub fn v(& self) -> f32  {
        self.v
    }
    /// current flight phase index
    pub fn current_phase(&self) -> usize {
        self.cur_phase
    }
    /// in glide phase should ship rotate
    pub fn rotate_spaceship(&self) -> bool {
        if self.cur_phase >= self.flight_phases.len() {
            return false;
        }
        match &self.flight_phases[self.cur_phase] {
            FlightPhase::Glide(glide) => glide.rotate_spaceship,
            _ => false,
        }
    }
    /// is current phase a glide (no acceleration)
    pub fn is_glide(&self) -> bool {
        if self.cur_phase >= self.flight_phases.len() {
            return false;
        }
        matches!(&self.flight_phases[self.cur_phase], FlightPhase::Glide(_glide))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flight_test() {
        let mut flight = Flight::new(TickMode::Rest);
        while flight.tick_rest(0.5) {
            println!("x={} t={} v={} a={}", flight.x, flight.t0 + flight.t_phase, flight.v, flight.a);
        }
    }

    #[test]
    fn star_flight_returns_to_earth() {
        let mut f = Flight::new_star_flight(TickMode::Rest);
        while f.tick_rest(0.5) {}
        let ship_in_earth = lorentz_transform(f.space_time_ship(), f.v_earth(), Flight::c());
        assert!(ship_in_earth.x.abs() < 1e-3);
    }

    #[test]
    fn tick_earth_is_uniform() {
        let mut f = Flight::new_star_flight(TickMode::Earth);
        let (v_e, c) = (f.v_earth(), Flight::c());
        let t_prime = |f: &Flight| lorentz_transform(f.space_time_ship(), v_e, c).t;
        let mut last = t_prime(&f);
        for _ in 0..15 {
            f.tick_earth(0.5);
            let t = t_prime(&f);
            assert!((t - last - 0.5).abs() < 1e-3);
            last = t;
        }
    }

    #[test]
    fn tick_spaceship_is_uniform_in_minkowski_metric() {
        let mut f = Flight::new_star_flight(TickMode::Spaceship);
        let mut last = f.space_time_ship();
        for _ in 0..15 { // bleibt in der ersten Beschleunigungsphase
            f.tick_spaceship(0.2);
            let p = f.space_time_ship();
            let ds2 = (p.t - last.t).powi(2) - (p.x - last.x).powi(2);
            assert!((ds2.sqrt() - 0.2).abs() < 1e-3);
            last = p;
        }
    }

    #[test]
    fn star_flight_twin_offset() {
        let (a, speed_max, l) = (0.06_f32, 0.9_f32, 3.0_f32);
        let mut f = Flight::new_star_flight_with(TickMode::Spaceship, a, speed_max, l);
        let (c, v_e) = (Flight::c(), f.v_earth());
        let phi = rapidity(relative_speed(speed_max, v_e, c), c);
        let expected = 4. * (phi.sinh() - phi) / a + 2. * l * (1. - 1. / phi.cosh());
        while f.tick_spaceship(0.2) {}
        assert!((f.time_earth() - f.tau_spaceship() - expected).abs() < 1e-2);
    }

    #[test]
    fn ship_and_earth_marker_coincide_at_end() {
        for (mode, dt) in [(TickMode::Rest, 0.5), (TickMode::Earth, 0.5), (TickMode::Spaceship, 0.2)] {
            let mut f = Flight::new_star_flight(mode);
            while f.tick(dt) {}
            let (s, e) = (f.space_time_ship(), f.space_time_earth());
            assert!((s.x - e.x).abs() < 1e-3 && (s.t - e.t).abs() < 1e-3);
        }
    }
}
