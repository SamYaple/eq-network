- Hear the player's own death on TAKP when a tick of damage, such as poison,
  or their own hand kills them. TAKP names that death to everybody but the
  player, so the session went on as if they lived, until the server closed it
  25 seconds later. It now takes the server's farewell, a trade's cancel in the
  player's own name with no trade open, for the death: `WorldEvent::Death` names
  the player, without a killer, and the session asks for the way home.
