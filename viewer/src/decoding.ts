// What the page knows of decoding that needs no browser to say: the codecs it asks the machine for ( `Hello.codecs` ), how a decoder
// that fails or hangs is judged, and which machines the page asked for H.264 only because H.265 did not play there. Used by the worker
// of the session ( ./worker/video.ts ) and by the desk ( ./desk.ts ); run by the tests with no decoder.

/** `Hello.codecs`: a bit for each codec the page decodes. */
export const BIT_H264 = 1, BIT_H265 = 2;

/** H.264 by any of its profiles at level 4.2: what every page has. */
const AVC = ["avc1.64002A", "avc1.4D402A", "avc1.42E02A"];

/**
 * H.265 is hardware work at the size and the rate of a desktop: a decoder of software would take the processor of the page. A machine
 * may send up to 4K, so the probe asks for a 4K picture, level 5.1, then for 1440p, level 5.0 - a hardware decoder that stops at
 * 1080p ( level 4 ) would accept the frames of a small display, and fail on the first key frame of a large one. Such a page asks for
 * H.264, which every decoder has at its level; a page that was wrong the other way is caught by `DecoderWatch` below.
 */
export const HEVC_PROBES: readonly VideoDecoderConfig[] = [
    { codec: "hvc1.1.6.L153.B0", codedWidth: 3840, codedHeight: 2160, hardwareAcceleration: "prefer-hardware" },
    { codec: "hvc1.1.6.L150.B0", codedWidth: 2560, codedHeight: 1440, hardwareAcceleration: "prefer-hardware" },
];

/** The codecs a browser decodes, as `Hello.codecs` has them, by what `can` says of a configuration. The probes run side by side. */
export async function probeMask(can: (config: VideoDecoderConfig) => Promise<boolean>): Promise<number> {
    const any = async (list: readonly VideoDecoderConfig[]) => {
        for (const config of list) if (await can(config)) return true;
        return false;
    };
    const [h264, h265] = await Promise.all([any(AVC.map(codec => ({ codec }))), any(HEVC_PROBES)]);
    return (h264 ? BIT_H264 : 0) | (h265 ? BIT_H265 : 0);
}

/** What to do about a decoder that failed. */
export const enum Verdict {
    /** A new decoder, at the next key frame. */
    RETRY,
    /** H.265 does not play here: connect again, asking for H.264 only. */
    H264,
    /** The decoder is stuck for good: connect again. */
    RECONNECT,
}

/**
 * Judges a decoder. A chunk went in and no frame came out - `stalled` - when the decoder hangs without a word ( a driver stall, a GPU
 * reset, a sleep and a wake ); a screen that does not change sends no chunk, so it is never a stall. `failed` counts the failures in a
 * row, the errors of the decoder and the stalls, with not one good frame between them: H.265 gets two, H.264 three, a stall - the
 * second one - ends it at once. A good frame forgives them all.
 */
export class DecoderWatch {
    /** No frame for this long, at the least, with a chunk waiting; a decoder not yet started takes longer for its first frame. */
    static readonly MIN_MS = 2000;
    static readonly FIRST_MS = 4000;
    private inFlight = 0;
    /** When the oldest chunk without a frame after it went in. */
    private since: number | undefined;
    private lastFed = 0;
    /** No frame came out of this decoder yet. */
    private first = false;
    /** The time between chunks, smoothed, the pauses of a quiet screen cut at 1.5 s: the stall waits three of them. */
    private gap = 0;
    failures = 0;
    stalls = 0;

    /** A chunk goes into the decoder. */
    fed(now: number): void {
        this.inFlight++;
        this.since ??= now;
        if (this.lastFed > 0) {
            const d = Math.min(1500, now - this.lastFed);
            this.gap = this.gap === 0 ? d : this.gap * 0.75 + d * 0.25;
        }
        this.lastFed = now;
    }

    /** A frame comes out. */
    out(now: number): void {
        this.first = false;
        this.inFlight = Math.max(0, this.inFlight - 1);
        this.since = this.inFlight > 0 ? now : undefined;
        this.failures = this.stalls = 0;
    }

    /** A new decoder: nothing is in it. */
    reset(): void {
        this.inFlight = 0;
        this.since = undefined;
        this.first = true;
    }

    limit(): number {
        return Math.max(this.first ? DecoderWatch.FIRST_MS : DecoderWatch.MIN_MS, 3 * this.gap);
    }

    stalled(now: number): boolean {
        return this.since !== undefined && now - this.since >= this.limit();
    }

    /** The decoder failed: `stall` - it hung, else it said so; `h265` - the codec of the frames. */
    failed(stall: boolean, h265: boolean): Verdict {
        this.failures++;
        if (stall) this.stalls++;
        if (this.stalls < 2 && this.failures < (h265 ? 2 : 3)) return Verdict.RETRY;
        return h265 ? Verdict.H264 : Verdict.RECONNECT;
    }
}

/** The machines that were asked for H.264 only: kept for the visit - `storage` is the page's `sessionStorage`, if it has one. */
export class Banned {
    private readonly set = new Set<string>();

    constructor(private readonly storage: Pick<Storage, "getItem" | "setItem"> | undefined, private readonly name = "rd.h264only") {
        try {
            for (const a of JSON.parse(storage?.getItem(name) ?? "[]") as unknown[]) if (typeof a === "string") this.set.add(a);
        } catch { /* nothing kept, or not readable */ }
    }

    has(address: string): boolean { return this.set.has(address); }

    add(address: string): void {
        this.set.add(address);
        try { this.storage?.setItem(this.name, JSON.stringify([...this.set].slice(-32))); } catch { /* a page that cannot keep it: the visit only */ }
    }
}

/** The bits `Hello.codecs` may have for a machine: H.265 not where it failed. */
export const codecsFor = (banned: boolean): number => banned ? BIT_H264 : BIT_H264 | BIT_H265;
