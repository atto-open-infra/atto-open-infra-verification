----------------------------- MODULE Handoff -----------------------------
EXTENDS Naturals, FiniteSets
CONSTANT Threshold
Voters == 1..3
Targets == {"B", "C"}
Nodes == {"A", "B", "C"}
VARIABLES vote, online, certified, owner, resident, pending, seen, effects
vars == <<vote, online, certified, owner, resident, pending, seen, effects>>

Init == /\ vote = [v \in Voters |-> "none"]
        /\ online = Voters
        /\ certified = {}
        /\ owner = "A"
        /\ resident = {"A"}
        /\ pending = TRUE
        /\ seen = FALSE
        /\ effects = 0

Toggle(v) ==
    /\ online' = IF v \in online THEN online \ {v} ELSE online \union {v}
    /\ UNCHANGED <<vote, certified, owner, resident, pending, seen, effects>>

Retire ==
    /\ resident = {"A"}
    /\ resident' = {}
    /\ UNCHANGED <<vote, online, certified, owner, pending, seen, effects>>

Reserve(v, n) ==
    /\ resident = {} /\ owner = "A"
    /\ v \in online /\ vote[v] = "none"
    /\ vote' = [vote EXCEPT ![v] = n]
    /\ UNCHANGED <<online, certified, owner, resident, pending, seen, effects>>

Certify(n) ==
    /\ Cardinality({v \in Voters : vote[v] = n}) >= Threshold
    /\ certified' = certified \union {n}
    /\ UNCHANGED <<vote, online, owner, resident, pending, seen, effects>>

Cutover(n) ==
    /\ n \in certified /\ owner = "A" /\ resident = {}
    /\ owner' = n
    /\ UNCHANGED <<vote, online, certified, resident, pending, seen, effects>>

Install(n) ==
    /\ owner = n /\ resident = {} /\ n \in certified
    /\ resident' = {n}
    /\ UNCHANGED <<vote, online, certified, owner, pending, seen, effects>>

Deliver ==
    /\ pending /\ resident # {}
    /\ effects' = IF seen THEN effects ELSE effects + 1
    /\ seen' = TRUE
    /\ UNCHANGED <<vote, online, certified, owner, resident, pending>>

Ack ==
    /\ seen /\ pending /\ resident # {}
    /\ pending' = FALSE
    /\ UNCHANGED <<vote, online, certified, owner, resident, seen, effects>>

Next == Retire \/ Deliver \/ Ack
        \/ (\E v \in Voters : Toggle(v))
        \/ (\E v \in Voters, n \in Targets : Reserve(v,n))
        \/ (\E n \in Targets : Certify(n) \/ Cutover(n) \/ Install(n))

SingleCertificate == Cardinality(certified) <= 1
Fenced == resident \subseteq {owner} /\ owner \in Nodes
NoDoubleEffect == effects <= 1
AckImpliesCommit == pending \/ (seen /\ effects = 1)
=============================================================================
