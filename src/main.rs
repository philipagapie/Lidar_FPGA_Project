use rust_hdl::prelude::*;
use std::fs::File;
use std::io::Write;

// Parametri de configurare
const DATA_WIDTH: usize = 16;

#[derive(LogicBlock)]
struct GroundSegmentation {
    // Porturi
    pub clock: Signal<In, Clock>,
    pub reset: Signal<In, Bit>,
    pub valid_in: Signal<In, Bit>,
    pub r_in: Signal<In, Signed<DATA_WIDTH>>,
    pub z_in: Signal<In, Signed<DATA_WIDTH>>,

    pub valid_out: Signal<Out, Bit>,
    pub is_ground: Signal<Out, Bit>,

    // Registri interni
    r_prev: DFF<Signed<DATA_WIDTH>>,
    z_prev: DFF<Signed<DATA_WIDTH>>,

    // Registri Pipeline
    stage1_valid: DFF<Bit>,
    delta_r: DFF<Signed<DATA_WIDTH>>,
    delta_z: DFF<Signed<DATA_WIDTH>>,
}

impl Default for GroundSegmentation {
    fn default() -> Self {
        Self {
            clock: Default::default(),
            reset: Default::default(),
            valid_in: Default::default(),
            r_in: Default::default(),
            z_in: Default::default(),
            valid_out: Default::default(),
            is_ground: Default::default(),
            r_prev: Default::default(),
            z_prev: Default::default(),
            stage1_valid: Default::default(),
            delta_r: Default::default(),
            delta_z: Default::default(),
        }
    }
}

impl Logic for GroundSegmentation {
    #[hdl_gen]
    fn update(&mut self) {
        // 1. Conectare Clock
        self.r_prev.clock.next = self.clock.val();
        self.z_prev.clock.next = self.clock.val();
        self.stage1_valid.clock.next = self.clock.val();
        self.delta_r.clock.next = self.clock.val();
        self.delta_z.clock.next = self.clock.val();

        // 2. Evitare latch-uri
        self.r_prev.d.next = self.r_prev.q.val();
        self.z_prev.d.next = self.z_prev.q.val();
        self.stage1_valid.d.next = false;
        self.delta_r.d.next = self.delta_r.q.val();
        self.delta_z.d.next = self.delta_z.q.val();

        self.valid_out.next = false;
        self.is_ground.next = false;

        // 3. LOGICA DE RESET
        if self.reset.val() {
            self.r_prev.d.next = 0.into();
            self.z_prev.d.next = 0.into();
            self.stage1_valid.d.next = false;
            self.delta_r.d.next = 0.into();
            self.delta_z.d.next = 0.into();
        } else {
            // --- STAGIU 1 ---
            if self.valid_in.val() {
                self.r_prev.d.next = self.r_in.val();
                self.z_prev.d.next = self.z_in.val();

                if self.r_in.val() > self.r_prev.q.val() {
                    self.delta_r.d.next = self.r_in.val() - self.r_prev.q.val();
                } else {
                    self.delta_r.d.next = self.r_prev.q.val() - self.r_in.val();
                }

                if self.z_in.val() > self.z_prev.q.val() {
                    self.delta_z.d.next = self.z_in.val() - self.z_prev.q.val();
                } else {
                    self.delta_z.d.next = self.z_prev.q.val() - self.z_in.val();
                }

                self.stage1_valid.d.next = true;
            }

            // --- STAGIU 2 ---
            if self.stage1_valid.q.val() {
                self.valid_out.next = true;

                if ((self.delta_z.q.val() * 100.into()) < (self.delta_r.q.val() * 17.into()))
                    & (self.delta_z.q.val() < 200.into())
                {
                    self.is_ground.next = true;
                } else {
                    self.is_ground.next = false;
                }
            }
        }
    }
}

fn main() {
    let mut uut = GroundSegmentation::default();

    uut.clock.connect();
    uut.reset.connect();
    uut.valid_in.connect();
    uut.r_in.connect();
    uut.z_in.connect();
    uut.valid_out.connect();
    uut.is_ground.connect();
    uut.connect_all();

    let verilog_code = generate_verilog(&uut);
    let mut file = File::create("ground_segmentation.v").unwrap();
    file.write_all(verilog_code.as_bytes()).unwrap();

    println!("Fisier generat: ground_segmentation.v");
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_hdl::sim::prelude::*;

    #[test]
    fn test_lidar_logic() {
        let mut uut = GroundSegmentation::default();
        uut.connect_all();

        let mut sim = Simulation::new();
        sim.add_clock(5, |x: &mut Box<GroundSegmentation>| {
            x.clock.next = !x.clock.val()
        });

        sim.add_testbench(move |mut sim: Sim<GroundSegmentation>| {
            let mut x = sim.init()?;

            x.reset.next = true;
            x = sim.wait(10, x)?;
            x.reset.next = false;

            x.valid_in.next = true;
            x.r_in.next = 100.into();
            x.z_in.next = 0.into();
            x = sim.wait(10, x)?;

            x.r_in.next = 200.into();
            x.z_in.next = 0.into();
            x = sim.wait(10, x)?;

            x.r_in.next = 350.into();
            x.z_in.next = 150.into();
            x = sim.wait(10, x)?;

            x.valid_in.next = false;
            x = sim.wait(50, x)?;

            sim.done(x)
        });

        sim.run_traced(
            Box::new(uut),
            1000,
            std::fs::File::create("lidar_waves.vcd").unwrap(),
        )
        .unwrap();
    }
}
