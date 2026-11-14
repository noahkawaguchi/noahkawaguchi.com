#[derive(Clone, Copy)]
struct TcpSegment<D: Direction> {
    seq_num: SeqPoint<D>,
    ack_num: SeqPoint<D::Rev>,
    window: SeqOffset<D::Rev>,
    /* Other fields */
}

#[derive(Debug, PartialEq, Eq)]
struct WindowState {
    snd_wnd: SeqOffset<Out>,
    snd_wl1: SeqPoint<In>,
    snd_wl2: SeqPoint<Out>,
}

// ANCHOR: new
#[derive(Debug, PartialEq, Eq)]
struct SynReceived;

#[derive(Debug, PartialEq, Eq)]
struct Established {
    window_state: WindowState,
}

/* Structs for other TCP states */

#[derive(Debug, PartialEq, Eq)]
enum TcpState {
    SynReceived(SynReceived),
    Established(Established),
    /* Variants for other TCP states */
}

#[derive(Debug, PartialEq, Eq)]
struct ConnState {
    tcp_state: TcpState,
    /* Other fields */
}

impl ConnState {
    fn new() -> Self { Self { tcp_state: TcpState::SynReceived(SynReceived) } }
}

impl SynReceived {
    fn establish(self, seg: TcpSegment<In>) -> Established {
        Established {
            window_state: WindowState {
                snd_wnd: seg.window,
                snd_wl1: seg.seq_num,
                snd_wl2: seg.ack_num,
            },
        }
    }
}

impl Established {
    fn update(self, seg: TcpSegment<In>) -> Self {
        if self.window_state.snd_wl1.precedes(seg.seq_num)
            || (self.window_state.snd_wl1 == seg.seq_num
                && self.window_state.snd_wl2.precedes_or_eq(seg.ack_num))
        {
            Self {
                window_state: WindowState {
                    snd_wnd: seg.window,
                    snd_wl1: seg.seq_num,
                    snd_wl2: seg.ack_num,
                },
            }
        } else {
            self
        }
    }
}

// ANCHOR: none
