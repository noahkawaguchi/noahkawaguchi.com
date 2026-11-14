#[derive(Debug, PartialEq, Eq)]
struct ConnState {
    tcp_state: TcpState,
    snd_wnd: SeqOffset<Out>,
    snd_wl1: SeqPoint<In>,
    snd_wl2: SeqPoint<Out>,
    /* Other fields */
}

impl ConnState {
    fn new() -> Self {
        Self {
            tcp_state: TcpState::SynReceived,
            // The offending placeholder zeros
            snd_wnd: SeqOffset::new(0),
            snd_wl1: SeqPoint::new(0),
            snd_wl2: SeqPoint::new(0),
        }
    }

    fn establish(mut self, seg: TcpSegment<In>) -> Self {
        self.tcp_state = TcpState::Established;
        self.update(seg) // Incorrect, should be set unconditionally
    }

    fn update(self, seg: TcpSegment<In>) -> Self {
        if self.snd_wl1.precedes(seg.seq_num)
            || (self.snd_wl1 == seg.seq_num
                && self.snd_wl2.precedes_or_eq(seg.ack_num))
        {
            Self {
                tcp_state: self.tcp_state,
                snd_wnd: seg.window,
                snd_wl1: seg.seq_num,
                snd_wl2: seg.ack_num,
            }
        } else {
            self
        }
    }
}
