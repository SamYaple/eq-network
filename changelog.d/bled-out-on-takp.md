- Let a player who bled out on TAKP die. An unconscious player loses a point
  every six seconds there, and at -11 HP the server waits for the client to
  report the death. The session held that report back until it could count what
  the player's items add, so the player lay there until something hit them. It
  now counts them (`inventory::takp_item_hit_points`), names the threshold to
  the host (`WorldEvent::DeathThreshold`) and takes `VitalsCommand::BledOut`.
  It also wants the server's own sign that the player bleeds, two reports one
  point apart, so that a wrong count alone kills nobody.
- `inventory::takp_item_hit_points` counts moves in flight as made, and still
  names them as unsettled. It counted nothing while there were any, and TAKP
  answers a move only when it refuses it.
