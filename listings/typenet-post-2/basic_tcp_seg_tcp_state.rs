#[derive(Clone, Copy)]
struct TcpSegment<D: Direction> {
    seq_num: SeqPoint<D>,
    ack_num: SeqPoint<D::Rev>,
    window: SeqOffset<D::Rev>,
    /* Other fields */
}

#[derive(Debug, PartialEq, Eq)]
enum TcpState {
    SynReceived,
    Established,
    /* Other TCP states */
}
