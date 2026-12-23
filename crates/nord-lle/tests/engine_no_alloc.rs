//! A warmed-up engine step (ARM tick double, message routing, DSP passes on the audio bus) must
//! not allocate. Own test binary because of the counting `#[global_allocator]`; counting is armed
//! per thread. The ARM here is [`FakeArm`]: ARM0 itself is not covered.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use nord_lle::arm::FakeArm;
use nord_lle::engine::{ChipNode, LleEngine, Precision};
use nord_sharc::core::Core;
use nord_sharc::runner::audio_bus::{BusNode, Dest, Route};
use nord_sharc::runner::audio_bus_node::{CoreNode, OutTap};
use nord_sharc::runner::audio_bus_sy::SyNode;
use nord_sharc::runner::live_sy::SyModel;
use nord_sharc::runner::pass::PassConfig;
use nord_sharc::runner::pass_sched::{Engine, PassJob};

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

fn count() {
    if ARMED.try_with(Cell::get).unwrap_or(false) {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
    }
}

// SAFETY: every call goes to the system allocator unchanged; the counter only adds.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        System.alloc(layout)
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count();
        System.alloc_zeroed(layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count();
        System.realloc(ptr, layout, size)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations(f: impl FnOnce()) -> u64 {
    COUNT.with(|c| c.set(0));
    ARMED.with(|a| a.set(true));
    f();
    ARMED.with(|a| a.set(false));
    COUNT.with(Cell::get)
}

/// A core whose pass clears the mailbox (`DM(I0,M0) = 0`) and jumps back to its idle pc.
fn pass_node(trigger: u32, input: Option<(u32, usize)>, engine: Engine) -> Box<dyn BusNode> {
    let mut core = Core::new(&vec![0u8; 0x24_0000]);
    for (at, parcel) in (0x12_0000..).zip([0x9004u32, 0x0000, 0x06be, 0x0012, 0x0000]) {
        core.dm_write(at, parcel).unwrap();
    }
    core.pc = 0x12_0000;
    core.i[0] = trigger;
    if engine == Engine::Uop {
        nord_sharc::runner::uop_pass::arm_for(&mut core, engine, 0, 0x12_0002, None).unwrap();
    }
    let job = PassJob {
        name: "pass".into(),
        core,
        cfg: PassConfig {
            trigger,
            idle_pc: 0x12_0002,
            max_steps: 100,
            irq: None,
        },
        msgs: Vec::new(),
        msg_base: 0,
        ping_pong: None,
        fx: None,
        isr: None,
        engine,
    };
    let out = OutTap::Block {
        base: 0xB_0300,
        frames: 4,
        sign: 1.0,
    };
    Box::new(CoreNode::new(job, input, out, 1))
}

/// An interrupt-driven sample chip with `RTI` in every vector.
fn sample_node(model: SyModel) -> Box<dyn BusNode> {
    let mut image = vec![0u8; 0x24_0000 + 2 * 12 * 20];
    for v in 0..20usize {
        let at = 0x24_0000 + 2 * 12 * v;
        for (k, p) in [0x0bbeu16, 1, 1].iter().enumerate() {
            image[at + 2 * k..at + 2 * k + 2].copy_from_slice(&p.to_le_bytes());
        }
    }
    let mut core = Core::new(&image);
    core.pc = 0x12_0000 + 3 * 100;
    core.mode1 |= 1 << 12;
    core.write_ureg(0x7D, 1 << 10);
    Box::new(SyNode::new("s", core, model, Vec::new(), 1))
}

fn engine(engine: Engine) -> LleEngine<FakeArm> {
    let chips = [
        // 8 frames in per pass, what the longest source (the SMP, two interrupts of 4) puts
        // out: a consumer slower than its sources would grow its FIFO without bound
        (0, 1, pass_node(0xC_02C1, Some((0xC_01BC, 8)), engine)),
        (1, 1, pass_node(0xB_00E1, None, engine)),
        (3, 0, sample_node(SyModel::new(2))),
        (4, 0, sample_node(SyModel::smp(2))),
    ];
    let chips = chips
        .into_iter()
        .map(|(comm, core, node)| ChipNode {
            comm,
            core,
            name: format!("c{comm}"),
            node,
        })
        .collect();
    let mut routes = vec![Route {
        from: 0,
        to: Dest::Host,
        gain: 1.0,
    }];
    for from in 1..4 {
        routes.push(Route {
            from,
            to: Dest::Node(0),
            gain: 0.25,
        });
    }
    LleEngine::new(FakeArm::default(), chips, routes, Precision::Exact).unwrap()
}

#[test]
fn the_counter_sees_an_allocation() {
    assert!(allocations(|| drop(std::hint::black_box(vec![0u32; 16]))) > 0);
}

#[test]
fn a_warmed_up_step_does_not_allocate() {
    for kind in [Engine::Interp, Engine::Uop] {
        let mut e = engine(kind);
        e.run_ticks(64).unwrap();
        e.reserve_host(64 * 1024);
        let before = e.host().left.len();
        let n = allocations(|| e.run_ticks(1024).unwrap());
        assert_eq!(n, 0, "{kind:?}");
        assert!(e.host().left.len() > before, "the passes ran");
        assert!(e.bus.queued(0) <= 8, "{}", e.bus.queued(0));
    }
}
