## ADDED Requirements

### Requirement: A process with no runtime looks at its child with no wait

weir SHALL give a process with no runtime a look at its child that does not wait. The look SHALL answer whether the child's leader has ended. Once the leader has ended, the look SHALL kill what is left of the child's group at once, remove the child's record, and give the leader's exit. Each later look, wait or end SHALL give the same exit.

#### Scenario: A look before and after the leader ends
- **WHEN** a process with no runtime starts `sh`, which starts `sleep` in the background, waits for its input to close and exits 3, and looks at it before and after its input closes
- **THEN** the first look answers that `sh` runs and its record is there, and a later look gives exit 3, `sleep` is killed, the child's record is gone, and a wait then gives exit 3

### Requirement: A process with no runtime ends its child with its grace

Where a process with no runtime ends a child, weir SHALL send `SIGTERM` to the child's group, wait for the leader for the call's grace, then send `SIGKILL` to the group, and wait at most 5 seconds more for the leader. Once the leader ends, weir SHALL kill what is left of the group, remove the child's record and give the leader's exit. The grace SHALL be the call's own, else 2 seconds.

#### Scenario: A child of a process with no runtime that ends on SIGTERM
- **WHEN** a process with no runtime ends a child `sh` with a grace of 10 seconds, which exits 7 half a second after `SIGTERM`
- **THEN** the end gives exit 7, and the child's record is gone

#### Scenario: A child of a process with no runtime that ignores SIGTERM
- **WHEN** a process with no runtime ends a child `sh` with a grace of 200 milliseconds, which ignores `SIGTERM` and whose `sleep` ignores it too
- **THEN** the end gives the child's end by `SIGKILL`, `sleep` is killed, and the child's record is gone

### Requirement: A resident counts its live children

weir SHALL give a resident the count of its live children as a watch. The count SHALL move when a child starts and when a child's group ends, and only then. A child of an earlier image that the resident owns again SHALL count.

#### Scenario: A count that follows the children
- **WHEN** a resident starts two children, then ends one, then the other
- **THEN** the count moves from 0 to 1 and to 2, then to 1, and a wait for 0 returns once the second has ended

#### Scenario: A child of an earlier image counts
- **WHEN** a resident owns again a child of an earlier image that runs, and then stops
- **THEN** the count is 1 while the child runs, and 0 once the stop has ended it

#### Scenario: A count that moves only when the number changes
- **WHEN** the groups held gain a group, gain the same group again, lose a group that they do not hold, then lose the group
- **THEN** the count moves to 1 at the first gain and to 0 at the loss, and moves at no other change
