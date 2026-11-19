// Patungan simulation engine — a faithful mirror of template/src/lib.rs.
//
// Same rules, same messages, same order of checks. Amounts here are whole TARI
// for readability; on-chain they are micro-Tari (1 TARI = 1,000,000 µT).
// This file has no DOM access so it can be unit-tested with node --test.

export const STATUS_OPEN = 0;
export const STATUS_RELEASED = 1;
export const STATUS_CANCELLED = 2;

export const MAX_TITLE_BYTES = 140;
export const MAX_CONTRIBUTORS = 64;

export const STATUS_LABELS = {
  [STATUS_OPEN]: "Open",
  [STATUS_RELEASED]: "Released",
  [STATUS_CANCELLED]: "Cancelled",
};

function byteLen(s) {
  return new TextEncoder().encode(s).length;
}

export class PatunganSim {
  /**
   * @param {object} opts
   * @param {string} opts.organizer - account label of the pot creator
   * @param {string} opts.seller - account label that receives the pot
   * @param {string} opts.title - what the group is buying
   * @param {number} opts.goal - goal in TARI, must be > 0
   * @param {number} opts.deadlineEpoch - last epoch for contributions
   * @param {number} opts.currentEpoch - epoch the sim starts at
   */
  constructor({ organizer, seller, title, goal, deadlineEpoch, currentEpoch }) {
    if (!title || byteLen(title) > MAX_TITLE_BYTES) {
      throw new Error("title must be 1 to 140 bytes");
    }
    if (!(goal > 0)) throw new Error("goal must be more than zero");
    if (!(deadlineEpoch > currentEpoch)) {
      throw new Error("deadline must be in the future");
    }
    this.organizer = organizer;
    this.seller = seller;
    this.title = title;
    this.goal = goal;
    this.deadlineEpoch = deadlineEpoch;
    this.currentEpoch = currentEpoch;
    this.vault = 0;
    /** @type {Map<string, number>} */
    this.contributions = new Map();
    this.contributorCount = 0;
    this.totalRaised = 0;
    this.status = STATUS_OPEN;
    /** @type {Array<{epoch:number, call:string, note:string}>} */
    this.events = [];
  }

  log(call, note) {
    this.events.push({ epoch: this.currentEpoch, call, note });
  }

  contribute(account, amount) {
    if (this.status !== STATUS_OPEN) throw new Error("pot is not open");
    if (this.currentEpoch > this.deadlineEpoch) {
      throw new Error("deadline has passed");
    }
    if (!(amount > 0)) throw new Error("contribution must be more than zero");
    if (!this.contributions.has(account)) {
      if (this.contributions.size >= MAX_CONTRIBUTORS) {
        throw new Error("too many contributors");
      }
      this.contributions.set(account, 0);
      this.contributorCount += 1;
    }
    this.contributions.set(
      account,
      this.contributions.get(account) + amount
    );
    this.vault += amount;
    this.totalRaised += amount;
    this.log(
      `pot.contribute(${account}, ${amount} TARI)`,
      `${account} contributed ${amount} TARI — total ${this.totalRaised}/${this.goal}`
    );
    return this.totalRaised;
  }

  release() {
    if (this.status !== STATUS_OPEN) throw new Error("pot is not open");
    if (this.vault < this.goal) throw new Error("goal not reached");
    const amount = this.vault;
    this.vault = 0;
    this.status = STATUS_RELEASED;
    this.log(
      `pot.release()`,
      `paid ${amount} TARI to the seller ${this.seller}`
    );
    return amount;
  }

  cancel(callerIsOwner) {
    if (!callerIsOwner) throw new Error("Access Denied");
    if (this.status !== STATUS_OPEN) throw new Error("pot is not open");
    if (this.totalRaised >= this.goal) {
      throw new Error("goal already reached, cannot cancel");
    }
    this.status = STATUS_CANCELLED;
    this.log(`pot.cancel()`, `pot cancelled by the organizer — refunds are open`);
  }

  refund(account) {
    const refundable =
      this.status === STATUS_CANCELLED ||
      (this.status === STATUS_OPEN &&
        this.currentEpoch > this.deadlineEpoch &&
        this.totalRaised < this.goal);
    if (!refundable) throw new Error("refunds are not open yet");
    const amount = this.contributions.get(account) || 0;
    if (amount === 0) return 0;
    this.contributions.set(account, 0);
    this.vault -= amount;
    this.log(
      `pot.refund(${account})`,
      `refunded ${amount} TARI to ${account}`
    );
    return amount;
  }

  info() {
    return {
      title: this.title,
      organizer: this.organizer,
      seller: this.seller,
      goal: this.goal,
      totalRaised: this.totalRaised,
      deadlineEpoch: this.deadlineEpoch,
      contributorCount: this.contributorCount,
      status: this.status,
      statusLabel: STATUS_LABELS[this.status],
      vault: this.vault,
      currentEpoch: this.currentEpoch,
      contributors: [...this.contributions.entries()]
        .filter(([, amount]) => amount > 0)
        .map(([account, amount]) => ({ account, amount })),
    };
  }
}
