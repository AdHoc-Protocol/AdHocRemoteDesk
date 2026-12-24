// Files between the page and the machine, the page's half: the worker of the session moves them ( ./worker/files.ts ), the page
// shows how it goes, offers to cancel and saves a file the machine sent. Files are picked, or dropped on the screen, in ./desk.ts.

export interface Files {
    /** How the transfer goes; `busy` - one goes on: it can be cancelled. */
    show(text: string, busy: boolean): void;
    /** Saves `blob` as `name`: the browser puts it in the downloads of this device. */
    save(blob: Blob, name: string): void;
    stop(): void;
}

/**
 * What the page knows of the transfer in the worker, from what the worker tells: one goes on, or not; and the files that the box of
 * the machine brought during it, which wait for its end. The session that ends takes the transfer with it, and tells no end: `reset`.
 */
export class Going {
    busy = false;
    private waits = false;

    /** The worker says a transfer goes on, or ended; `true` - it ended, and the files of the box that waited are to be asked for now. */
    told(busy: boolean): boolean {
        this.busy = busy;
        if (busy || !this.waits) return false;
        this.waits = false;
        return true;
    }

    /** The box brought files: `true` - ask for them now; `false` - they wait for the end of the transfer. */
    brought(): boolean {
        if (this.busy) this.waits = true;
        return !this.busy;
    }

    /** The session is over: its transfer is gone, and so is what waited for it. */
    reset(): void {
        this.busy = false;
        this.waits = false;
    }
}

/**
 * `status` shows how the transfer goes, `cancelButton` is shown while it goes.
 */
export function start(status: HTMLElement, cancelButton: HTMLElement): Files {
    return {
        show(text, busy) {
            status.textContent = text;
            cancelButton.hidden = !busy;
        },
        save(blob, name) {
            const url = URL.createObjectURL(blob);
            const link = document.createElement("a");
            link.href = url;
            link.download = name;
            link.click();
            setTimeout(() => URL.revokeObjectURL(url), 60_000);
        },
        stop() {
            status.textContent = "";
            cancelButton.hidden = true;
        },
    };
}
