# Description

This project aims to fuck around with clients trying to organize themselves using consensus.

The idea is:

1. a bunch of clients ask the Service Discovery for other possible friends
2. Bunch of clients communicate to each other
3. Whenever they agree that they have enough friends
4. They create a group and try to decide on a favourite number 
5. If they reach consensus, they save their favorite current number, disband the group and try to reach new friends to decide on new favourite numbers
6. The first client that reaches the same favourite number three times, will turn off.
7. The final objective is all the N clients to reach their favourite number.


## Current Limitations

1. Leader is elected on player creation 
2. No Discovery Service and no client handshake with Discovery to populate

## Current Definitions

1. A leader is a player, but doesnt guess.