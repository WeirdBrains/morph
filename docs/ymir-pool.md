# Using a Ymir pool from Morph

Copyright Weird Brains LLC. Morph can run a companion's model turns on a [Ymir](https://github.com/WeirdBrains/ymir) pool: Settings > Agents > Run on > Ymir pool. There are two ways for a profile and a pool to find each other, depending on whose Weirdnet identity the pool has.

## The pool has this profile's identity

The Ymir nodes and your Morph devices are linked devices of one identity. Settings > Agents > Link to Ymir shows the profile's **Identity** and **This device**'s peer id (compare them with `ymirctl pool devices` on a node), and a field for a node's `weirdnet-ymir://link/…` code (from `ymirctl pool link`). Paste it, press **Link Ymir node**, then give the password and the six digits. A profile without an identity goes the other way: Identity > Link from another device, then `ymirctl pool add 'CODE'` on a Ymir node that holds the identity.

## The pool has an identity of its own

The profile keeps its own identity and the pool keeps its own. The pool's owner lets the profile in as a **guest** with a share:

1. In Settings > Agents > Link to Ymir, copy the profile's **Identity** (or press **Copy `ymirctl pool share`**, which copies the whole command) and send it to the pool's owner.
2. On a Ymir node that holds the pool's identity the owner runs `ymirctl pool share <your identity>` (options: `--label`, `--peer` to pin one device, `--models`, `--expires 7d`, `--scopes`). It records the grant, which syncs to every inference node, and prints a `wnet-pool1:` token and a `weirdnet-pool://share/…` link.
3. Paste the link (or the token, or everything `ymirctl` printed) into **Open share link** and press the button. Morph keeps it for the profile and asks the pool at once.
4. Set Run on to Ymir pool. **Remove share** forgets the link. The owner can cut a guest off on every node with `ymirctl pool unshare <your identity>`; Morph's connection is closed within seconds.

What a guest gets: the model catalog and chat (and embeddings and speech out), with the owner's model allowlist. Never the owner's conversations, wake cards, tasks, admin, model management or training. The link carries only the pool's name, its owner's identity and the nodes' peer ids and addresses, no secret; who gets in is the owner's grant for this profile's identity, checked on every request. Morph presents the profile's own user key and this device's certificate, so a profile whose identity owns the shared pool ignores the share and uses the linked devices instead.

The share is kept in `ymir-share.json` in the profile directory, encrypted at rest like the profile's other files once it has an identity. A profile needs an identity to be a guest.

## Check connection

With Run on set to Ymir pool, **Check connection** in the Pool model row asks the pool's nodes again now instead of when the retry timer ends, and says what happened without freezing the window:

- *Asking the pool…* while the nodes are being asked.
- *Connected through your linked Ymir devices (or the shared pool, as a guest), N nodes: M chat models (K ready).*
- *Not connected.* and the reason: the owner hasn't shared the pool with this identity yet, has stopped sharing it, the share expired, the grant pins other devices, the nodes don't answer, the node is too old (it needs Ymir 0.23 or newer for shares), or this profile is locked or its sync node isn't running.

The pool's state line and the Link to Ymir card follow the same state.

## What is tested, what isn't

Tested in-process with two separate identities (one is the pool owner's node serving the catalog with the guest rules, the other a profile's sync node): refused before the grant, the catalog and live updates after it, cut off within the owner's recheck once unshared, an expired link refused, an own-identity share ignored. Not tested: over real networks or a relay, against a running Ymir node, and the `weirdnet-pool://` link as an operating-system link handler (opening one from another app doesn't reach Morph yet; paste it).
