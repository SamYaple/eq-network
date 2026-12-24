- An accepted group invitation that comes to nothing, as when the group has
  filled up meanwhile, no longer keeps later ones from the player for the rest
  of the zone stay. Others are held back for 10 seconds, or until the server
  tells what came of it. On Project 1999 those were refused, and so was the
  player's own invitation of others.
  - **Breaking:** `WaitedRequest` gained `GroupJoin`, so a match on it needs
    another arm. `WorldEvent::RequestWait` tells how it stands.
