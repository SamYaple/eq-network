use super::{tests::session, *};
use crate::Transport;

#[test]
fn valid_ack_and_statistics_without_application_expose_the_exact_receive_clock() {
    for (opcode, body) in [(0x15, vec![0, 0]), (8, vec![0; 38])] {
        let (mut connection, _peer) = session();
        let before = Instant::now().checked_sub(Duration::from_secs(1)).unwrap();
        connection.last_receive = before;
        let packet = connection.datagram(opcode, &body);
        assert!(connection.accept(&packet).unwrap().is_none());
        assert!(connection.last_receive > before);
        assert_eq!(
            Transport::last_received_at(&connection),
            Some(connection.last_receive)
        );
    }
}

#[test]
fn invalid_crc_short_and_wrong_session_controls_do_not_refresh_the_exact_clock() {
    let (mut connection, _peer) = session();
    let before = connection.last_receive;
    let mut bad_crc = connection.datagram(0x15, &[0, 0]);
    let last = bad_crc.last_mut().unwrap();
    *last ^= 1;
    for packet in [
        vec![0],
        bad_crc,
        connection.datagram(5, &8_u32.to_be_bytes()),
    ] {
        assert!(connection.accept(&packet).unwrap().is_none());
        assert_eq!(connection.last_receive, before);
        assert_eq!(Transport::last_received_at(&connection), Some(before));
    }
}
