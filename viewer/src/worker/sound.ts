// The sound of the session in the worker: Opus on the wire, 48 kHz, the machine's stereo, the microphone mono, in packets of 20 ms.
// WebCodecs decode and encode it here; the worklets live on the page ( an AudioContext is only there, ../audio.ts ) and take and
// give 16-bit samples, the channels interleaved - each talks to the worker over a port of its own: the samples do not pass the
// thread of the page. The buffers of the samples and of the packets go round - worker, worklet, worker - and are not allocated
// anew for each packet.

import Viewer from "../../protocol/gen/Viewer";
import Session from "../../protocol/gen/Session/Connection";
import Actor0 from "../../protocol/gen/Session/Actor0";
import Base_ from "../../protocol/gen/Base_";
import { M } from "../messages";
import { toPage } from "./page";
import * as lossy from "./lossy";

const Working = Actor0.State.Working;

/** Buffers and packets kept for the next ones, at most. */
const KEPT = 8;
const RATE = 48_000;
/** The most bytes of one Opus packet ( RFC 6716 ). */
const MAX_PACKET = 1_276;
/** Samples a channel of 20 ms. */
const FRAME = RATE / 50;

/**
 * `AudioPacket` as the worker takes and sends it: no pack and no array allocated for each. Taken: its bytes go from the receive
 * buffer straight into the packet's own buffer, and the decoder takes them from there. Sent: the encoder fills the packet's buffer,
 * and the transmit buffer is filled from it.
 */
class Sound extends Viewer.AudioPacket {
    bytes = new Uint8Array(MAX_PACKET);
    private length = 0;

    /** `heard` - the packet is in: `bytes`, `length` of them. */
    constructor(private readonly heard?: (bytes: Uint8Array) => void) { super(); }

    /** To send the packet of the encoder. */
    carry(chunk: EncodedAudioChunk): Sound {
        if (chunk.byteLength > this.bytes.length) this.bytes = new Uint8Array(chunk.byteLength);
        chunk.copyTo(this.bytes);
        this.length = chunk.byteLength;
        return this;
    }

    /** The bytes of the packet carried. */
    sound(): Uint8Array { return this.bytes.subarray(0, this.length); }

    protected get _data(): object { return this.bytes; }
    protected get _data_len(): number { return this.length; }
    protected _data̍(_: Base_.Transmitter, __: Base_.Transmitter.Slot, item: number, dst: Uint8Array): void {
        dst.set(this.bytes.subarray(item, item + dst.length));
    }

    protected _data_new(_: Base_.Receiver, __: Base_.Receiver.Slot, items_count: number): void {
        if (items_count > this.bytes.length) this.bytes = new Uint8Array(items_count);
        this.length = items_count;
    }
    protected _dataˎ(_: Base_.Receiver, __: Base_.Receiver.Slot, item: number, src: Uint8Array): void {
        this.bytes.set(src, item);
        if (item + src.length === this.length) this.heard?.(this.bytes.subarray(0, this.length));
    }
}

/** The sound of a connection nobody listens to: taken in and dropped. */
const ignored = new Sound();
Viewer._Allocator.DEFAULT.new_AudioPacket = () => ignored;

export interface Audio {
    /** The port of the player: the sound of the machine goes there from now on. */
    player(port: MessagePort): void;
    /** The sound of the machine on or off. */
    sound(on: boolean): void;
    /** The port of the microphone: it is on. */
    mic(port: MessagePort): void;
    /** The microphone is off; `tell` - the machine is told so. */
    micOff(tell: boolean): void;
    /** A packet of the machine's sound came as a datagram; `lost` - how many went missing just before it. */
    datagram(bytes: Uint8Array, lost: number): void;
    stop(): void;
}

export function start(conn: Session): Audio {
    let player: MessagePort | undefined;
    // off till the user turns it on; a machine of before starts it as a viewer comes in, so it is told
    let on = false;
    Working.ONE.transmitter.send_Viewer_AudioControl(false, conn);
    let mic: MessagePort | undefined;

    // ── the machine's sound: Opus to 16-bit stereo for the player ──

    const played: ArrayBuffer[] = []; // buffers the player is done with: the next samples go in them
    const left = new Float32Array(FRAME * 6), right = new Float32Array(FRAME * 6); // a packet of 120 ms at most
    let decoder: AudioDecoder | undefined;
    let heardAt = 0; // microseconds of the packets, one after another: the decoder needs a time for each
    /** The first byte of the last packet - the table of contents of Opus: a packet of this one byte alone is a lost packet, which the
     *  decoder makes up from what it heard. The browser that fails on it is not asked again: silence takes its place. */
    let toc = -1;
    let concealing = true;
    let askedToConceal = false;
    const decoded = (data: AudioData) => {
        const frames = data.numberOfFrames, stereo = data.numberOfChannels > 1;
        if (player && on && frames <= left.length) {
            data.copyTo(left, { planeIndex: 0, format: "f32-planar" });
            if (stereo) data.copyTo(right, { planeIndex: 1, format: "f32-planar" });
            const free = played.pop();
            const buffer = free !== undefined && free.byteLength === frames * 4 ? free : new ArrayBuffer(frames * 4);
            const out = new Int16Array(buffer), r = stereo ? right : left;
            for (let i = 0, j = 0; i < frames; i++, j += 2) {
                const a = left[i]!, b = r[i]!;
                out[j] = a < 0 ? Math.max(-32768, a * 32768) : Math.min(32767, a * 32767);
                out[j + 1] = b < 0 ? Math.max(-32768, b * 32768) : Math.min(32767, b * 32767);
            }
            player.postMessage(buffer, [buffer]);
        }
        data.close();
    };
    /** The packet `bytes`; `lost` - how many went missing before it: each is made up, as the decoder guesses it - or, where it cannot,
     *  20 ms of silence take its place, so the sound keeps its length and the player's queue does not run dry. */
    const play = (bytes: Uint8Array, lost: number) => {
        if (!player || !on) return;
        if (decoder === undefined || decoder.state === "closed") {
            if (typeof AudioDecoder === "undefined") return;
            decoder = new AudioDecoder({ output: decoded, error: () => {
                if (askedToConceal) concealing = false; // this decoder does not take a packet of one byte
                askedToConceal = false;
                decoder = undefined;
            } });
            decoder.configure({ codec: "opus", sampleRate: RATE, numberOfChannels: 2 });
        }
        for (let i = 0; i < lost; i++) {
            if (concealing && toc >= 0) {
                askedToConceal = true;
                decoder.decode(new EncodedAudioChunk({ type: "key", timestamp: heardAt, data: Uint8Array.of(toc) }));
            } else {
                const silence = played.pop();
                const buffer = silence !== undefined && silence.byteLength === FRAME * 4 ? silence : new ArrayBuffer(FRAME * 4);
                new Int16Array(buffer).fill(0);
                player.postMessage(buffer, [buffer]);
            }
            heardAt += 20_000;
        }
        if (bytes.length > 0) toc = bytes[0]!;
        askedToConceal = false;
        decoder.decode(new EncodedAudioChunk({ type: "key", timestamp: heardAt, data: bytes }));
        heardAt += 20_000;
    };
    const heard = (bytes: Uint8Array) => {
        lossy.audioOnStream();
        play(bytes, 0);
    };
    const receiving = new Sound(heard);
    Viewer._Allocator.DEFAULT.new_AudioPacket = src => src === conn.receiver ? receiving : ignored;

    // ── the microphone: 16-bit mono to Opus ──

    /** A packet of the microphone is on the wire, or never got there: it waits for the next packet of the encoder. */
    const sending: Sound[] = [];
    const sent = (packet: Sound) => { if (sending.length < KEPT) sending.push(packet); };
    const onSoundSent = (packet: Viewer.AudioPacket, c: Session) => { if (c === conn) sent(packet as Sound); };

    let encoder: AudioEncoder | undefined;
    let spokenAt = 0;
    const encoded = (chunk: EncodedAudioChunk) => {
        if (!mic) return;
        const packet = (sending.pop() ?? new Sound()).carry(chunk);
        // the channel of datagrams is up: the packet goes there, and a late one is of no use; else on the stream, as it always did
        if (lossy.audio(packet.sound())) return sent(packet);
        if (!Working.ONE.transmitter.send_AudioPacket(packet, conn)) sent(packet);
    };

    const micOff = (tell: boolean) => {
        mic?.close();
        mic = undefined;
        if (encoder !== undefined && encoder.state !== "closed") encoder.close();
        encoder = undefined;
        if (tell) Working.ONE.transmitter.send_Viewer_MicrophoneControl(false, conn);
    };

    const onMicError = (c: Session) => {
        if (c !== conn) return;
        micOff(false);
        toPage({ t: M.MIC_ERROR });
    };

    Working.OnSerialized.AudioPacket.handlers.subscribe(onSoundSent);
    Working.OnReceived.Machine_MicrophoneError.handlers.subscribe(onMicError);

    return {
        player(port: MessagePort) {
            player?.close();
            player = port;
            port.onmessage = (e: MessageEvent<ArrayBuffer>) => { if (played.length < KEPT) played.push(e.data); };
        },
        sound(value: boolean) {
            on = value;
            Working.ONE.transmitter.send_Viewer_AudioControl(on, conn);
        },
        mic(port: MessagePort) {
            micOff(false);
            if (typeof AudioEncoder === "undefined") return onMicError(conn);
            mic = port;
            encoder = new AudioEncoder({ output: encoded, error: () => onMicError(conn) });
            encoder.configure({ codec: "opus", sampleRate: RATE, numberOfChannels: 1, bitrate: 32_000 }); // speech: clear at 32 kbit/s
            // 20 ms of samples: copied into the encoder's own data, the buffer goes back to the microphone at once
            port.onmessage = (e: MessageEvent<ArrayBuffer>) => {
                const samples = e.data;
                if (encoder !== undefined && encoder.state === "configured") {
                    const data = new AudioData({ format: "s16", sampleRate: RATE, numberOfFrames: samples.byteLength >> 1, numberOfChannels: 1, timestamp: spokenAt, data: samples });
                    spokenAt += (samples.byteLength >> 1) * 1_000_000 / RATE;
                    encoder.encode(data);
                    data.close();
                }
                port.postMessage(samples, [samples]);
            };
            Working.ONE.transmitter.send_Viewer_MicrophoneControl(true, conn);
        },
        micOff,
        datagram: play,
        stop() {
            micOff(false);
            player?.close();
            player = undefined;
            if (decoder !== undefined && decoder.state !== "closed") decoder.close();
            decoder = undefined;
            Working.OnSerialized.AudioPacket.handlers.unsubscribe(onSoundSent);
            Working.OnReceived.Machine_MicrophoneError.handlers.unsubscribe(onMicError);
            Viewer._Allocator.DEFAULT.new_AudioPacket = () => ignored;
        },
    };
}
