using org.unirail.Meta;

// AdHoc RemoteDesk: the description of its protocol.
//
// A page in a browser sees and controls a remote computer or phone ( Windows, Linux, macOS, Android ). This file describes every
// message between the page and the program on the remote side, and the order in which they may go.
//
// This file is the input of AdHoc ( https://github.com/AdHoc-Protocol/AdHoc-protocol ), a generator of network code. It is
// written in C#, but it is not a program: it only describes the network layer of the whole system. From this file, AdHocAgent
// generates the network code of each side, in the language of that side:
//
//   Viewer   the page in the browser                       TypeScript   ->  viewer/protocol/
//   Machine  the program on the remote computer or phone   Rust         ->  host/protocol/
//
// Both sides then send and receive the same bytes, and nobody writes their network code by hand. Open this file and the
// generated code side by side, and compare: each pack below becomes a class in TypeScript and a struct in Rust, with the same
// fields and the same comments.
//
// How to read this file:
//
//   - `interface RemoteDesk` is the project: the whole system.
//   - A `struct … : Host` is a host: one program of the system. The comment above a host names the language of its code:
//     `InTS` is TypeScript, `InRS` is Rust.
//   - A `class` is a pack: one message. Its fields are the data that the message carries. A pack declared inside a host is a
//     message that this host sends. A pack declared in the project itself ( "shared" below ) is a message that both hosts send.
//   - The type of a field also says how the value goes on the wire, in as few bytes as possible:
//       `[MinMax(0, 15)] byte screen`        a number from 0 to 15: it takes 4 bits
//       `[D(+64)] string name`               text of at most 64 characters ( a string without `[D]` holds at most 255 )
//       `[D(65_536)] Binary[,,] data`        raw bytes, from none up to 65 536
//       `[D(16)] Display[,,] displays`       a list of up to 16 other packs
//       `bool? enable`, `VideoFormat? format` a field with `?` can be absent: an absent field takes one bit
//       `ulongJS mac`                        a 64-bit number that TypeScript holds as a plain number
//     A string and a nested pack can always be absent, with or without `?`.
//   - `interface Session : Connects<Viewer, Machine>` is the connection between the two hosts, at the end of the file. `Viewer`
//     is its left side and `Machine` is its right side. Its empty structs are its states, and the attributes on each state say
//     which side may send which packs in that state. The comment above the connection explains how to read them.
//   - A `/// <summary>` comment goes into the generated code too, as the documentation of that pack or field. A `//` comment
//     stays only here.
//   - The two tables right below ( `packs` and `project` ) are numbers that AdHocAgent gives to the packs, the hosts, the
//     connection and its states. AdHocAgent also adds the short marks such as `/*ÿ*/` at the end of the attributes of the
//     states. AdHocAgent writes and keeps all of them: do not change them by hand.
//
// To change the protocol, change this file, then generate the code again with AdHocAgent: `AdHocAgent RemoteDesk.cs generated`
// ( see "Built with AdHoc" in README.md ).
namespace org.unirail.RemoteDesk
{
    /** packs
        <see cref='AudioPacket'/>ā                     1
        <see cref='ClipboardEvent'/>Ā                  0
        <see cref='ClipboardFiles'/>į                  37
        <see cref='FileTransfer'/>Ă
        <see cref='FileTransfer.Data'/>Ą               3
        <see cref='FileTransfer.Done'/>ą               4
        <see cref='FileTransfer.Error'/>Ĉ              7
        <see cref='FileTransfer.Error.Kind'/>Ī
        <see cref='FileTransfer.Metadata'/>ă           2
        <see cref='FileTransfer.RequestTransfer'/>ć    6
        <see cref='FileTransfer.Success'/>Ć            5
        <see cref='FractionalCoordinate'/>ÿ
        <see cref='Machine.ActiveDisplay'/>Ĥ           32
        <see cref='Machine.Allowed'/>Ĵ
        <see cref='Machine.Audience'/>ğ                29
        <see cref='Machine.Browsed'/>ņ                 54
        <see cref='Machine.Browsed.Result'/>ŉ
        <see cref='Machine.Changed'/>ō                 59
        <see cref='Machine.CursorShape'/>ĥ             33
        <see cref='Machine.Denied'/>Ğ                  28
        <see cref='Machine.DirectAnswer'/>ĺ            45
        <see cref='Machine.Display'/>ģ
        <see cref='Machine.DropTarget'/>ļ              48
        <see cref='Machine.DropTarget.Kind'/>Ľ
        <see cref='Machine.Elevation'/>Ĩ               36
        <see cref='Machine.Elevation.State'/>Į
        <see cref='Machine.Entry'/>Ņ
        <see cref='Machine.Entry.Kind'/>ň
        <see cref='Machine.HostCursorPosition'/>Ħ      34
        <see cref='Machine.MadeFolder'/>Ň              55
        <see cref='Machine.MicrophoneError'/>ħ         35
        <see cref='Machine.Privacy'/>ĵ                 42
        <see cref='Machine.Privacy.State'/>ķ
        <see cref='Machine.Restart'/>Ķ                 43
        <see cref='Machine.Restart.State'/>ĸ
        <see cref='Machine.VideoFormat'/>ġ
        <see cref='Machine.VideoFormat.Codec'/>Ļ
        <see cref='Machine.VideoLayout'/>Ģ             31
        <see cref='Machine.VideoPacket'/>Ġ             30
        <see cref='Machine.Welcome'/>ĝ                 27
        <see cref='Reason'/>ĩ
        <see cref='Viewer.AudioControl'/>Ė             20
        <see cref='Viewer.BrowseRequest'/>Ł            50
        <see cref='Viewer.CatcherRequest'/>ŀ           49
        <see cref='Viewer.ClientResolution'/>Ĕ         18
        <see cref='Viewer.ClipboardFilesRequest'/>ĳ    41
        <see cref='Viewer.DeleteRequest'/>Ō            58
        <see cref='Viewer.DirectOffer'/>Ĺ              44
        <see cref='Viewer.DropAt'/>ľ                   46
        <see cref='Viewer.DropInto'/>ń                 53
        <see cref='Viewer.ElevationRequest'/>Ĝ         26
        <see cref='Viewer.EventTime'/>Ē                16
        <see cref='Viewer.FetchRequest'/>Ń             52
        <see cref='Viewer.GrabSelection'/>Ŀ            47
        <see cref='Viewer.Hello'/>ĉ                    8
        <see cref='Viewer.KeyEvent'/>Ċ                 9
        <see cref='Viewer.KeyframeRequest'/>Ě          24
        <see cref='Viewer.MakeFolder'/>ł               51
        <see cref='Viewer.Mark'/>ē                     17
        <see cref='Viewer.Mark.Kind'/>ĭ
        <see cref='Viewer.MicrophoneControl'/>ė        21
        <see cref='Viewer.MouseButton'/>č              12
        <see cref='Viewer.MouseButton.Button'/>ī
        <see cref='Viewer.MouseDelta'/>Ď               13
        <see cref='Viewer.MouseMove'/>Č                11
        <see cref='Viewer.MouseWheel'/>ď               14
        <see cref='Viewer.MoveRequest'/>ŋ              57
        <see cref='Viewer.PrivacyRequest'/>İ           38
        <see cref='Viewer.RenameRequest'/>Ŋ            56
        <see cref='Viewer.RestartRequest'/>ı           39
        <see cref='Viewer.SelectDisplay'/>Ę            22
        <see cref='Viewer.TakeControl'/>ě              25
        <see cref='Viewer.TextEvent'/>ċ                10
        <see cref='Viewer.TouchEvent'/>Đ               15
        <see cref='Viewer.TouchEvent.Kind'/>Ĭ
        <see cref='Viewer.TouchPoint'/>đ
        <see cref='Viewer.VideoAck'/>ę                 23
        <see cref='Viewer.VideoControl'/>ĕ             19
        <see cref='Viewer.Wake'/>Ĳ                     40
    */
    /** project
        <see cref='RemoteDesk'/>ƧƉǾŨĎ

        hosts
        <see cref='Viewer'/>ÿ
        <see cref='Machine'/>Ā

        connections
        <see cref='Session'/>ÿ

        states
        <see cref='Session.Granting'/>Ā
        <see cref='Session.Start'/>ÿ
        <see cref='Session.Working'/>ā
    */
    // The project: the whole system. Everything below is declared inside it.
    public interface RemoteDesk
    {
        // ═════════════════════════ shared: the packs that both hosts use ═════════════════════════
        //
        // A pack declared here, outside the hosts, is a message that both the page and the machine send ( such as the clipboard,
        // sound and files ), or a part that other packs hold ( such as `FractionalCoordinate` ).

        /// <summary>
        /// A point on a display of the machine. `x` and `y` are fractions of the width and the height of the display: 0 is the
        /// left or top edge, 65535 is the right or bottom edge. So the point does not depend on the size of the page's window.
        /// The precision is about one and a half pixels on a display 100 000 pixels wide.
        /// `screen` is the number of the display, as the machine numbered it in its last `VideoLayout`.
        /// </summary>
        public class FractionalCoordinate
        {
            ushort                   x;
            ushort                   y;
            [MinMax(0, 15)] byte     screen;
        }

        /// <summary>Why the machine refuses a login. `Machine.Denied` carries it.</summary>
        public enum Reason
        {
            /// <summary>An error that is none of the ones below.</summary>
            UNEXPECTED,
            /// <summary>The token is wrong.</summary>
            AUTHENTICATION_FAILED,
            /// <summary>Too many logins failed: the machine refuses all logins for a while.</summary>
            HOST_OVERLOAD,
            /// <summary>The machine has as many viewers as it can take.</summary>
            FULL,
        }

        /// <summary>
        /// The clipboard. When the user copies something on one side, this pack takes it to the other side. It is text ( UTF-8, each
        /// line ends with `\n` ) or a picture ( PNG ). Files on the clipboard go in `ClipboardFiles` instead.
        /// </summary>
        public class ClipboardEvent
        {
            /// <summary>The text, or the picture: 16 MiB at most, enough for a screenshot of a large display in PNG.</summary>
            [D(16_777_216)] Binary[,,] data;

            /// <summary>`data` is a picture in PNG, not text. All browsers and systems take PNG on their clipboards.</summary>
            bool image;
        }

        /// <summary>
        /// One packet of sound: 20 ms, compressed with Opus. From the machine to the page, it is the sound of the machine ( 48 kHz,
        /// stereo ). From the page to the machine, it is the microphone of the viewer ( 48 kHz, mono ).
        /// </summary>
        public class AudioPacket
        {
            [D(65_536)] Binary[,,]       data;
        }

        /// <summary>
        /// There are files on the clipboard.
        /// From the machine to the page: the user of the machine copied files. The page does not take them yet: when its user pastes,
        /// the page asks for them with `Viewer.ClipboardFilesRequest`.
        /// From the page to the machine: the files that the page just sent ( with `FileTransfer.Metadata.clipboard` set ) are now on
        /// the clipboard of the machine, so the paste of the viewer can follow.
        /// </summary>
        public class ClipboardFiles
        {
            /// <summary>
            /// The names of the files and folders that the user copied, one on each line. Only the copied items themselves, not what is
            /// inside the folders.
            /// </summary>
            [D(+16_384)] string names;

            /// <summary>How many files there are in all, the ones inside the folders too, and their size in bytes.</summary>
            uint    count;
            ulongJS bytes;
        }

        /// <summary>
        /// A file sent from one side to the other. The sender sends `Metadata`, then the file in `Data` chunks, then `Done`. The
        /// receiver answers `Success` or `Error`.
        /// Files go in groups: the files of one drop, one paste or one folder. The sender may send the next `Metadata` before the
        /// answer for the file before it arrives. It keeps at most 64 files, and at most 64 MiB, without an answer. Each file gets
        /// exactly one answer, in the order of the files: `Success` ( alone, or merged with `count` ) or `Error`.
        /// An `Error` of any kind but `CANCELED` fails only the file it belongs to. The receiver drops the `Data` of that file up
        /// to the next `Metadata`, and the files that follow go on. `CANCELED`, from either side, ends the whole group: the chunks
        /// that are already on the way are dropped.
        /// `FileTransfer` itself is never sent: it only holds the packs of a transfer together.
        /// </summary>
        public class FileTransfer
        {
            /// <summary>The name and the size of the file. It always comes before the first `Data`.</summary>
            public class Metadata
            {
                /// <summary>
                /// The name of the file. For a file of the clipboard, its path inside the copied folder, with the folders separated
                /// by `/`.
                /// </summary>
                [D(+1_024)] string filename;

                /// <summary>The size in bytes, as the sender knows it at the start. `Done` ends the file, not this count.</summary>
                ulongJS size;

                /// <summary>
                /// The file is a part of a paste from the clipboard: it goes beside the other files of the paste, not to the
                /// Downloads folder.
                /// </summary>
                bool clipboard;

                /// <summary>
                /// How many files come after this one in the same group. 0: this is the last file of the group, so the receiver
                /// knows that the group ends. Absent: the sender does not know.
                /// </summary>
                uint? following;
            }

            /// <summary>The next chunk of the file: 64 KiB at most.</summary>
            public class Data { [D(65_536)] Binary[,,] data; }

            /// <summary>Comes after the last chunk: the file is complete.</summary>
            public class Done { }

            /// <summary>
            /// The receiver saved the file.
            /// </summary>
            public class Success
            {
                /// <summary>
                /// How many files this answer covers, the ones that follow one another. The receiver may merge its answers. Absent: 1.
                /// </summary>
                uint? count;
            }

            /// <summary>The page asks for a file of the machine. The user of the machine picks the file, and the machine sends it.</summary>
            public class RequestTransfer { }

            /// <summary>
            /// The file of this answer failed, or the user cancelled. `CANCELED` ends the whole group. Any other kind fails only the
            /// file that the answer belongs to, and the files that follow go on.
            /// </summary>
            public class Error
            {
                public enum Kind { CANCELED, PROTOCOL_ERROR, PERMISSION_DENIED, OUT_OF_DISK_SPACE, IO_ERROR, }

                /// <summary>What went wrong. The page shows the user a message for each kind.</summary>
                Kind kind;

                /// <summary>The error code of the system call that failed, when there is one.</summary>
                int? api_error_code;
            }
        }

        // ═════════════════════════ the viewer: the page in the browser ═════════════════════════
        //
        // A host: one program of the system. The packs declared inside it are the messages that the page sends.
        //
        // The comment under the summary tells AdHocAgent how to generate the code of this host. `InTS` asks for TypeScript. The
        // first `InTS`, with `--`, applies only to the packs listed under it: for them, the generated code holds no data, and the
        // page's own code gives the data. So a frame of video or a packet of sound reaches the decoder with no copy and no new
        // memory. The last `InTS` is the default for all other packs: their generated classes hold the data themselves.

        /// <summary>
        /// The viewer: the page in the browser. It shows the screen of the remote computer or phone and controls it with the
        /// keyboard, the mouse and touch. It also shares the clipboard, files and the microphone. Its code is in TypeScript.
        /// </summary>
        /**
        <see cref="InTS"/>--
        <see cref='Machine.VideoPacket'/>
        <see cref='AudioPacket'/>
        <see cref="InTS"/>
        */
        struct Viewer : Host
        {
            // ── login: the first pack of the session ──

            /// <summary>
            /// The login. The page sends the token that the machine expects, and the machine answers `Machine.Welcome` or
            /// `Machine.Denied`. How the token gets from the remote user to the viewer ( in a chat, in a mail ) is not a part of the
            /// protocol. In the session, the token travels encrypted, like everything else.
            /// </summary>
            public class Hello
            {
                [D(+256)] string token;
                [D(+64)]  string client_name; // the name of the viewer, as the user of the machine sees it

                /// <summary>
                /// The video codecs that the page can decode, one bit each: 1 is H.264, 2 is H.265 ( HEVC ). The machine picks the best
                /// one that it can encode and says it in `Machine.VideoFormat.codec`. An absent field means H.264 only, as the
                /// pages of version 1.0 are.
                /// </summary>
                [MinMax(0, 3)] byte? codecs;
            }

            // ── input: the keyboard, the mouse, touch ──

            /// <summary>
            /// A key went down or up. The key is the physical key, as a USB HID usage: the usage page in the upper 16 bits ( 0x07 for
            /// the keyboard, 0x0C for consumer keys such as volume ), the usage in the lower 16 bits. The machine applies its own
            /// keyboard layout, so the key gives the same character as on a keyboard plugged into the machine.
            /// </summary>
            public class KeyEvent
            {
                bool                           pressed;
                [MinMax(0, 0x0C_FFFF)] uint    usb_keycode;

                /// <summary>
                /// The state of Caps Lock and Num Lock that the machine sets before the key. Each is absent when the page does not
                /// know it for sure ( macOS has no Num Lock ).
                /// </summary>
                bool? caps_lock_state;
                bool? num_lock_state;
            }

            /// <summary>
            /// Text from an input method that is not a physical keyboard: an on-screen keyboard, gesture typing, voice input. The
            /// machine types the characters as they are.
            /// </summary>
            public class TextEvent { [D(+1_024)] string text; }

            /// <summary>The pointer moved to this point.</summary>
            public class MouseMove { FractionalCoordinate at; }

            /// <summary>A mouse button went down or up at this point.</summary>
            public class MouseButton
            {
                public enum Button { LEFT, MIDDLE, RIGHT, BACK, FORWARD, }

                Button               button;
                bool                 down;
                FractionalCoordinate at;
            }

            /// <summary>
            /// The pointer moved by this much, in pixels of the viewer's screen. The page sends this pack instead of `MouseMove`
            /// while the pointer is locked in the page ( for example, in a game ).
            /// </summary>
            public class MouseDelta
            {
                short dx;
                short dy;
            }

            /// <summary>
            /// The mouse wheel turned, in 120ths of a notch, in the direction it would scroll on the viewer's side. A positive
            /// value scrolls away from the user: up, or to the right.
            /// </summary>
            public class MouseWheel
            {
                short x;
                short y;
            }

            /// <summary>Touch: fingers on the screen of the viewer's device.</summary>
            public class TouchEvent
            {
                /// <summary>
                /// START: new fingers touch the screen. MOVE: fingers that touch the screen moved. END: fingers left the screen.
                /// CANCEL: the system took the touch away. It is like END, but the machine may handle it differently.
                /// </summary>
                public enum Kind { START, MOVE, END, CANCEL, }

                Kind                      kind;

                /// <summary>Only the fingers that changed: usually one for START, END and CANCEL, several for MOVE.</summary>
                [D(10)] TouchPoint[,,]    points;
            }

            /// <summary>One finger of a `TouchEvent`.</summary>
            public class TouchPoint
            {
                [MinMax(0, 31)] byte          id;       // the same finger has the same id from START to END
                FractionalCoordinate          at;
                [MinMax(0, 4095)] ushort      radius_x; // the size of the touch, in pixels of the machine
                [MinMax(0, 4095)] ushort      radius_y;
                [MinMax(0, 359)] ushort       angle;    // degrees from the y-axis
                byte                          pressure; // 0 … 255 for 0 … 1
            }

            /// <summary>
            /// The time on the viewer's clock, in milliseconds, sent before a burst of input. The machine returns it in
            /// `VideoPacket.latest_event_ms` of the first frame that it captures after the input. So the page sees how long its
            /// input takes to show on the screen.
            /// </summary>
            public class EventTime { uint ms; }

            // ── marks: drawing over the screen ──

            /// <summary>
            /// A mark that the viewer draws over the screen of the machine, to show its user where to tap or which field to fill.
            /// The mark shows at once and fades by itself. The page sends it while the viewer draws: each pack carries the points
            /// added to the stroke since the last pack. Any viewer can draw, not only the one that controls.
            /// </summary>
            public class Mark
            {
                /// <summary>
                /// LINE: drawn by hand. RING: a ring around the first point ( a tap of the viewer, meaning "here" ). ARROW: from
                /// the first point to the last.
                /// </summary>
                public enum Kind { LINE, RING, ARROW, }

                Kind                      kind;
                /// <summary>The number of the stroke. A pack with another number starts a new stroke.</summary>
                byte                      stroke;
                /// <summary>The viewer finished the stroke: it starts to fade now.</summary>
                bool                      done;
                /// <summary>The colour, one of the few that the page offers: 0 red, 1 yellow, 2 green, 3 blue.</summary>
                [MinMax(0, 3)] byte       color;
                [MinMax(0, 15)] byte      screen;
                /// <summary>
                /// The points added, as x, y, x, y … Each is a fraction of the display, from 0 to 65535, as in `FractionalCoordinate`.
                /// </summary>
                [D(512)] ushort[,,]       points;
            }

            // ── control: what the page asks of the machine ──

            /// <summary>
            /// The size of the viewer's window for a display. The machine may change the resolution of that display to fit the
            /// window. All zero: the machine restores the resolution that the display had before.
            /// </summary>
            public class ClientResolution
            {
                ushort                    width;  // pixels of the viewer's device
                ushort                    height;
                [MinMax(0, 15)] byte      screen;
            }

            /// <summary>
            /// The video on or off ( off while the page is hidden ), and the most frames in a second. An absent field keeps its
            /// current value.
            /// </summary>
            public class VideoControl
            {
                bool?                         enable;
                [MinMax(1, 120)] byte?        framerate;

                /// <summary>
                /// The most that the page wants the video to take, in kilobits a second: a small number for a slow or metered link.
                /// The machine goes up to it only when its own encoder and the link allow.
                /// </summary>
                [MinMax(250, 200_000)] uint?  max_kbps;
            }

            /// <summary>The sound of the machine on or off.</summary>
            public class AudioControl { bool enable; }

            /// <summary>
            /// The machine plays the viewer's microphone, or stops. The newest request counts. When the machine cannot play the
            /// sound, it answers `Machine.MicrophoneError`.
            /// </summary>
            public class MicrophoneControl { bool enable; }

            /// <summary>Which display of the machine to show.</summary>
            public class SelectDisplay { [MinMax(0, 15)] byte screen; }

            /// <summary>
            /// The page showed this frame. The page sends it for each frame, in the order the frames came. The machine sends new
            /// frames only as the page confirms the earlier ones, so the video never runs ahead of a slow network.
            /// </summary>
            public class VideoAck { uint frame_id; }

            /// <summary>The video decoder of the page needs a key frame: it just started, or it lost its state.</summary>
            public class KeyframeRequest { }

            /// <summary>
            /// The viewer takes the control of the machine. From now on, the input of this viewer goes to the machine, and the input
            /// of the other viewers does not. Each viewer sees the screen, but only one controls it. The machine tells every viewer
            /// with `Machine.Audience`.
            /// </summary>
            public class TakeControl { }

            // ── rights: what only the viewer that controls may ask ──

            /// <summary>
            /// The viewer asks for the rights of an administrator ( Windows ). The user of the machine confirms in the prompt of
            /// UAC, and the program on the machine starts again as administrator. Then the input of the viewer reaches the windows
            /// of programs that run as administrator too. The machine answers `Machine.Elevation`.
            /// </summary>
            public class ElevationRequest { }

            /// <summary>
            /// Privacy on or off. With privacy on, the screen of the machine goes black for whoever sits at it, and its own mouse
            /// and keyboard do nothing, but the viewer still sees and controls. Only the viewer that controls may ask. The machine
            /// tells every viewer with `Machine.Privacy`.
            /// </summary>
            public class PrivacyRequest { bool on; }

            /// <summary>The viewer that controls asks the machine to restart. The machine answers `Machine.Restart`.</summary>
            public class RestartRequest { }

            /// <summary>
            /// Wake another computer of the machine's network ( Wake-on-LAN ). The machine sends the "magic packet" for this MAC
            /// address to the broadcast addresses of its networks. The viewer that controls asks. The page knows the MAC from
            /// `Machine.Welcome.mac` of the computer to wake, from an earlier session with that computer.
            /// </summary>
            public class Wake { ulongJS mac; }

            /// <summary>
            /// The viewer pastes files that are on the clipboard of the machine. The machine sends them as `FileTransfer`, with
            /// `FileTransfer.Metadata.clipboard` set.
            /// </summary>
            public class ClipboardFilesRequest { }

            /// <summary>
            /// The page drags files over the screen of the machine, at this point. With `commit` false, the machine only tells what
            /// is under the point: it answers `Machine.DropTarget`. With `commit` true, the machine checks again and keeps the
            /// target for the files that follow ( their `FileTransfer.Metadata` has no `clipboard` flag ). Only the viewer that
            /// controls may send it.
            /// </summary>
            public class DropAt
            {
                FractionalCoordinate at;
                [MinMax(0, 15)] byte screen;
                bool                 commit;

                /// <summary>
                /// The machine drops the files as a real drag and drop onto the program under the point ( a program that takes a drop
                /// but is no folder ), instead of the downloads folder. Only used with `commit`. A machine that cannot do it ignores it.
                /// </summary>
                bool                 real;
            }

            /// <summary>
            /// The page asks the machine to show a small window ( the "catcher" ) on its screen, or to hide it. The user drags files
            /// from a window of the file manager of the machine onto it, and the machine then offers those files with
            /// `Machine.ClipboardFiles`, as if the user had copied them. Only the viewer that controls may send it.
            /// </summary>
            public class CatcherRequest
            {
                bool                 on;
                [MinMax(0, 15)] byte screen;
            }

            /// <summary>
            /// The page asks for the files that are selected in the window of the file manager under this point. The machine answers
            /// `Machine.ClipboardFiles` ( `count` 0 when nothing is selected ), and the page then asks for the files with
            /// `Viewer.ClipboardFilesRequest`, as for files that were copied on the machine.
            /// </summary>
            public class GrabSelection
            {
                FractionalCoordinate at;
                [MinMax(0, 15)] byte screen;
            }

            /// <summary>
            /// The page asks for a direct way to the machine, past the relay. `line` is the page's line of WebRTC ( `rd1o.…` ), as
            /// on way ④. The machine answers `Machine.DirectAnswer`. When the page and the machine meet directly, the page logs in
            /// again over that direct way and leaves this session.
            /// </summary>
            public class DirectOffer { [D(+1_024)] string line; }

            // ── the file panel: the disks and folders of the machine ──

            /// <summary>
            /// The page lists a folder of the machine, for its file panel. `path` is absolute, with `/` between the parts: `C:/Users/x`,
            /// the root of a disk is `C:/`, and `/home/x` on Linux and macOS. Absent: the roots of the machine ( its disks and the
            /// shortcuts of the user ). The machine answers `Machine.Browsed` with the same `id`. Only the viewer that controls may send
            /// it, and only when `Machine.Allowed.browse` is set.
            /// </summary>
            public class BrowseRequest
            {
                uint                 id;   // the machine copies it into its answer
                [D(+4_096)] string?  path;

                /// <summary>How many entries of the folder the machine skips: the page asks for the next part of a long folder with it.</summary>
                uint                 skip;
            }

            /// <summary>
            /// The page makes a new folder named `name` inside the folder `path`. The machine answers `Machine.MadeFolder` with the
            /// same `id`. The same limits as for `BrowseRequest` apply.
            /// </summary>
            public class MakeFolder
            {
                uint                 id;
                [D(+4_096)] string   path;
                [D(+255)] string     name;
            }

            /// <summary>
            /// The page asks for a file or a folder of the machine. The machine sends it as `FileTransfer`, with
            /// `FileTransfer.Metadata.clipboard` not set. For a folder, the machine sends all the files inside it, with names such as
            /// `top/sub/file`, and sets `FileTransfer.Metadata.following` in each, so the page knows where the folder ends. The
            /// limits of the files of the clipboard apply. The same limits as for `BrowseRequest` apply.
            /// </summary>
            public class FetchRequest { [D(+4_096)] string path; }

            /// <summary>
            /// The page chooses the folder `path` for the files that follow ( their `FileTransfer.Metadata` has no `clipboard` flag ).
            /// It has the effect of `DropAt` with `commit` set on a folder, but the page names the folder itself. The machine answers
            /// `Machine.DropTarget`: `FOLDER` with the name of the folder, or `NONE` when it refuses. The files that follow are one
            /// group: the page may send them without waiting for the answer for each file, and sets `FileTransfer.Metadata.following`.
            /// The same limits as for `BrowseRequest` apply.
            /// </summary>
            public class DropInto { [D(+4_096)] string path; }

            // ── the file panel: changes of the files of the machine ( the machine must allow them: `Machine.Allowed.modify` ) ──

            /// <summary>
            /// The page gives a new name to a file or a folder of the machine. `path` is the item, and `name` is the new name of its
            /// last part: the item stays in the same folder. `name` is a file name, not a path: it has no `/` and no `\`. The machine
            /// never replaces an item that has the new name. It answers `Machine.Changed` with the same `id`. Only the viewer that
            /// controls may send it, and only when `Machine.Allowed.modify` and `Machine.Allowed.browse` are set. The machine does
            /// one change at a time for each viewer. The same limits as for `BrowseRequest` apply.
            /// </summary>
            public class RenameRequest
            {
                uint                 id;   // the machine copies it into its answer
                [D(+4_096)] string   path;
                [D(+255)] string     name;
            }

            /// <summary>
            /// The page moves, or copies, files and folders of the machine into the folder `to`. Each item keeps its name. The
            /// machine never replaces an item that has the same name in `to`: that item fails with `EXISTS`. The machine answers
            /// `Machine.Changed` with the same `id`, when all the items are done. The same rules as for `RenameRequest` apply.
            /// </summary>
            public class MoveRequest
            {
                uint                         id;
                [D(256, +4_096)] string[,,]  paths;   // from 1 to 256 items
                [D(+4_096)] string           to;      // the folder that gets the items
                bool                         copy;    // copy the items, and do not move them
            }

            /// <summary>
            /// The page deletes files and folders of the machine. The machine moves them to the trash of its user, so the user can
            /// get them back there. It never deletes an item for good: when an item cannot go to the trash, the item fails with
            /// `TRASH_FAILED`. The machine answers `Machine.Changed` with the same `id`, when all the items are done. The same rules
            /// as for `RenameRequest` apply.
            /// </summary>
            public class DeleteRequest
            {
                uint                         id;
                [D(256, +4_096)] string[,,]  paths;   // from 1 to 256 items
            }
        }

        // ═════════════════════════ the machine: the program on the remote computer or phone ═════════════════════════
        //
        // A host: one program of the system. The packs declared inside it are the messages that the machine sends.
        //
        // `InRS` asks for Rust. As on the viewer, the first `InRS`, with `--`, applies only to `VideoPacket`: the program's own code
        // gives the data of a frame, so the frame goes from the encoder to the network with no copy. The last `InRS` is the default
        // for all other packs.

        /// <summary>
        /// The machine: the program on the remote computer or phone ( Windows, Linux, macOS, Android ). It captures the displays
        /// and the sound, compresses the video, and passes the input of the viewer to the system. Its code is in Rust.
        /// </summary>
        /**
        <see cref="InRS"/>--
        <see cref='Machine.VideoPacket'/>
        <see cref="InRS"/>
        */
        struct Machine : Host
        {
            // ── login: the answers to `Viewer.Hello` ──

            /// <summary>The token is right: the viewer is in, and the session starts. The page learns what the machine is and can do.</summary>
            public class Welcome
            {
                [D(+64)] string host_name; // the name of the computer or phone

                /// <summary>The program on the machine runs as administrator ( Windows ).</summary>
                bool administrator;

                /// <summary>
                /// The machine is a phone or a tablet. Its input is touch, its buttons Back, Home and Recents, and text typed into the
                /// field in focus. So the page shows these buttons, and sends what the viewer types as `Viewer.TextEvent`, because a
                /// phone has no keyboard layout. The buttons go as `Viewer.KeyEvent` with consumer keys: Back 0x0C0224, Home 0x0C0223,
                /// Recents 0x0C01A2.
                /// </summary>
                bool phone;

                /// <summary>What the user of the machine lets the viewers do. The page offers only that.</summary>
                Allowed allowed;

                /// <summary>
                /// The program starts by itself with the system ( a service of Windows ). After a restart, the machine comes back with
                /// the same line, and the viewer connects again with nobody at the machine.
                /// </summary>
                bool autostart;

                /// <summary>
                /// The network card through which the machine reaches the internet: its MAC address, and its network ( the address
                /// with the host bits zero, and the number of bits in the mask ). The page keeps them. Later, it can wake this machine
                /// through another computer of the same network ( `Viewer.Wake` ). Absent: unknown.
                /// </summary>
                ulongJS?                  mac;
                uint?                     network;
                [MinMax(0, 32)] byte?     network_bits;
            }

            /// <summary>
            /// What the user of the machine lets the viewers do. The machine also refuses what it does not let, so a changed page gets
            /// no more.
            /// </summary>
            public class Allowed
            {
                /// <summary>The keyboard, the mouse and touch.</summary>
                bool input;
                bool clipboard;
                bool files;
                /// <summary>The viewer hears the sound of the machine.</summary>
                bool sound;
                /// <summary>The machine plays the microphone of the viewer.</summary>
                bool microphone;
                /// <summary>Privacy: `Viewer.PrivacyRequest`.</summary>
                bool privacy;
                /// <summary>A restart: `Viewer.RestartRequest`.</summary>
                bool restart;
                /// <summary>
                /// The file panel: `Viewer.BrowseRequest`, `Viewer.MakeFolder`, `Viewer.FetchRequest` and `Viewer.DropInto`. The user of
                /// the machine must turn it on: it is off unless the program is told to allow it.
                /// </summary>
                bool browse;
                /// <summary>
                /// The page changes the files of the machine: `Viewer.RenameRequest`, `Viewer.MoveRequest` and `Viewer.DeleteRequest`.
                /// It works only together with `browse` and `files`. The user of the machine must turn it on: it is off unless the
                /// program is told to allow it.
                /// </summary>
                bool modify;
            }

            /// <summary>The token is wrong, or the machine refuses the login for another reason. Then the connection closes.</summary>
            public class Denied
            {
                Reason                      reason;
                [MinMax(0, 10)] byte?       attempts_left; // how many more wrong tokens the machine takes before it refuses all logins for a while
            }

            /// <summary>
            /// Who watches the machine and who controls it, as seen by the viewer that gets this pack. The machine sends it to each
            /// viewer when something changes. The viewer that came in last controls. When the viewer that controls leaves, the
            /// viewer that watches the longest controls next.
            /// </summary>
            public class Audience
            {
                [MinMax(1, 16)] byte watchers;   // how many viewers are in, this one too
                bool                 yours;      // this viewer controls the machine
                [D(+64)] string      controller; // the name of the viewer that controls

                /// <summary>
                /// The machine takes no input now. This happens on a phone whose user has not let RemoteDesk control it yet ( its
                /// accessibility service is off ). The machine sends `Audience` again when this changes. Until then, the viewer that
                /// controls can only watch.
                /// </summary>
                bool                 no_input;
            }

            // ── video: the screen ──

            /// <summary>
            /// One frame of video of a display, compressed with the codec that `format` names ( H.264 or H.265 ). `format` comes with the first frame of a display and each
            /// time the size changes.
            /// </summary>
            public class VideoPacket
            {
                [MinMax(0, 15)] byte           screen;
                uint                           frame_id; // the page confirms each frame with `Viewer.VideoAck`

                /// <summary>A key frame: the page can decode it alone, without the frames before it.</summary>
                bool                           keyframe;
                VideoFormat?                   format;

                /// <summary>The compressed frame: Annex B form, with the parameter sets in front of a key frame.</summary>
                [D(16_777_216)] Binary[,,]     data;

                /// <summary>Milliseconds: from the capture of the screen to the encoder, and in the encoder.</summary>
                ushort capture_ms;
                ushort encode_ms;

                /// <summary>The newest `Viewer.EventTime.ms` that the machine had when it captured this frame.</summary>
                uint? latest_event_ms;
            }

            /// <summary>The size of the frame, in pixels of the display.</summary>
            public class VideoFormat
            {
                /// <summary>H264: Annex B, as of version 1.0. H265: HEVC in Annex B too, with VPS, SPS and PPS in front of a key frame.</summary>
                public enum Codec { H264, H265, }

                ushort width;
                ushort height;
                Codec  codec;

                /// <summary>
                /// The machine saves power now ( a phone with a low battery, or its owner asked for it ): the frame rate is capped and a
                /// screen that stands still is repeated rarely. The page may tell its user why the picture is slower. Every key frame
                /// carries it.
                /// </summary>
                bool   saving;
            }

            /// <summary>The displays of the machine, for the viewer to choose from ( `Viewer.SelectDisplay` ).</summary>
            public class VideoLayout
            {
                [D(16)] Display[,,]           displays;
            }

            /// <summary>One display of the machine in `VideoLayout`.</summary>
            public class Display
            {
                [MinMax(0, 15)] byte  screen; // its number: other packs name the display by it
                ushort                width;  // pixels
                ushort                height;
                [D(+64)] string       name;
            }

            /// <summary>The display that the user of the machine works on now.</summary>
            public class ActiveDisplay { [MinMax(0, 15)] byte screen; }

            /// <summary>
            /// The shape of the pointer. The page draws the pointer itself, so the pointer moves at once and does not wait for the
            /// video.
            /// </summary>
            public class CursorShape
            {
                [MinMax(1, 256)] ushort     width;
                [MinMax(1, 256)] ushort     height;
                [MinMax(0, 255)] byte       hotspot_x; // the point of the pointer that clicks
                [MinMax(0, 255)] byte       hotspot_y;
                [D(262_144)] Binary[,,]     bgra;   // the pixels, 4 bytes each: width * height * 4
            }

            /// <summary>
            /// Where the pointer of the machine itself is. The page draws the pointer there while the pointer is locked in the page,
            /// or while the user of the machine moves it. Absent: the page hides it and shows its own pointer again.
            /// </summary>
            public class HostCursorPosition { FractionalCoordinate? at; }

            /// <summary>The machine cannot play the viewer's microphone: its sound device failed.</summary>
            public class MicrophoneError { }

            /// <summary>The answer to `Viewer.ElevationRequest`.</summary>
            public class Elevation
            {
                /// <summary>
                /// ASKING: the prompt of UAC is on the screen of the machine.
                /// CONFIRMED: the program on the machine starts again as administrator. The connection closes, and the page connects
                /// again.
                /// DECLINED: the user of the machine said no.
                /// ALREADY: the program already runs as administrator.
                /// FAILED: the prompt could not show.
                /// NOT_NEEDED: the system of the machine lets the input reach every window as it is ( Linux, macOS ).
                /// </summary>
                public enum State { ASKING, CONFIRMED, DECLINED, ALREADY, FAILED, NOT_NEEDED, }

                State state;
            }

            /// <summary>The state of privacy on the machine. The machine sends it to every viewer at the login and when it changes.</summary>
            public class Privacy
            {
                /// <summary>
                /// ON: the screen is black at the machine, and its own mouse and keyboard do nothing.
                /// OFF: privacy is off.
                /// FAILED: privacy could not turn on.
                /// NOT_SUPPORTED: the system of the machine cannot do it ( it needs Windows 10, version 2004, or later ).
                /// </summary>
                public enum State { ON, OFF, FAILED, NOT_SUPPORTED, }

                State state;
            }

            /// <summary>The answer to `Viewer.RestartRequest`.</summary>
            public class Restart
            {
                /// <summary>
                /// STARTED: the system restarts now, and the connection closes.
                /// FAILED: the system refused to restart.
                /// NOT_ALLOWED: the user of the machine does not let the viewers restart it.
                /// </summary>
                public enum State { STARTED, FAILED, NOT_ALLOWED, }

                State state;
            }

            /// <summary>
            /// The answer to `Viewer.DirectOffer`: the line of WebRTC of the machine ( `rd1a.…` ). Absent: the machine does not try
            /// the direct way, and the session stays on the relay.
            /// </summary>
            public class DirectAnswer { [D(+1_024)] string? line; }

            /// <summary>
            /// The answer to `Viewer.DropAt`: what the files would go to, if the page dropped them there.
            /// </summary>
            public class DropTarget
            {
                /// <summary>
                /// NONE: nothing can be dropped there.
                /// DOWNLOADS: the downloads folder.
                /// FOLDER: the folder of an open window of the file manager.
                /// DESKTOP: the desktop folder.
                /// APP: a program that takes no drop here. The files go to the downloads folder.
                /// </summary>
                public enum Kind { NONE, DOWNLOADS, FOLDER, DESKTOP, APP, }

                Kind kind;

                /// <summary>A short name for the page to show: the name of the folder, or of the program.</summary>
                [D(+256)] string? label;
            }

            /// <summary>One entry of a folder, or one root, in `Browsed`.</summary>
            public class Entry
            {
                /// <summary>
                /// FILE: a file.
                /// FOLDER: a folder.
                /// LINK: a symbolic link, a junction or another reparse point. The page shows it. The machine never enters it.
                /// DRIVE: a fixed disk ( a root ).
                /// REMOVABLE: a removable disk ( a root ).
                /// NETWORK: a network disk ( a root ).
                /// OPTICAL: an optical disk ( a root ).
                /// HOME: a shortcut of the user, such as Desktop, Downloads or Documents ( a root ).
                /// </summary>
                public enum Kind { FILE, FOLDER, LINK, DRIVE, REMOVABLE, NETWORK, OPTICAL, HOME, }

                [D(+255)] string name;
                Kind             kind;
                ulongJS          size;     // bytes; 0 for a folder
                ulongJS          modified; // milliseconds since 1970-01-01 UTC; 0 when unknown
                bool             hidden;

                /// <summary>Free and total bytes of a disk. Only for a root, else 0.</summary>
                ulongJS          free;
                ulongJS          total;

                /// <summary>The label of a disk or the full name of a shortcut. Only for a root.</summary>
                [D(+256)] string? label;
            }

            /// <summary>The answer to `Viewer.BrowseRequest`.</summary>
            public class Browsed
            {
                /// <summary>
                /// OK: the answer is in `entries`.
                /// NOT_FOUND: there is no such folder.
                /// DENIED: the system refused the user of the machine.
                /// NOT_A_FOLDER: the path names a file.
                /// BAD_PATH: the path breaks the rules of a path, or goes through a link.
                /// OFF: the user of the machine does not let the viewers use the file panel.
                /// BUSY: the machine has too many requests of this viewer, or the folder took too long.
                /// EXISTS: ( `MadeFolder` and `Changed` only ) there is already an entry with this name.
                /// FAILED: ( `MadeFolder` and `Changed` only ) the system could not do it for another reason.
                /// TRASH_FAILED: ( `Changed` only ) the item cannot go to the trash, and the machine does not delete it for good.
                /// PROTECTED: ( `Changed` only ) a path that the machine never changes, such as a disk, the system folders or the
                /// folder of this program.
                /// </summary>
                public enum Result { OK, NOT_FOUND, DENIED, NOT_A_FOLDER, BAD_PATH, OFF, BUSY, EXISTS, FAILED, TRASH_FAILED, PROTECTED, }

                uint                 id;       // the `id` of the request
                Result               result;

                /// <summary>The path that the machine listed, in its clean form. Absent for the roots.</summary>
                [D(+4_096)] string?  path;

                /// <summary>Up to 500 entries: the folders first, then the files, each group by name without regard to case.</summary>
                [D(500)] Entry[,,]   entries;

                /// <summary>There are more entries in the folder: ask again with `skip` raised by the number of `entries`.</summary>
                bool                 more;
            }

            /// <summary>The answer to `Viewer.MakeFolder`.</summary>
            public class MadeFolder
            {
                uint                 id;       // the `id` of the request
                Browsed.Result       result;   // the values are those of `Browsed.Result`
            }

            /// <summary>
            /// The answer to `Viewer.RenameRequest`, `Viewer.MoveRequest` or `Viewer.DeleteRequest`. The machine sends one `Changed`
            /// for each request, when it has done all the items or has failed on them. The values of `result` are those of
            /// `Browsed.Result`.
            /// </summary>
            public class Changed
            {
                uint                 id;       // the `id` of the request

                /// <summary>OK: the machine did all the items. Else: the result of the first item that failed.</summary>
                Browsed.Result       result;

                /// <summary>How many items the machine did.</summary>
                uint                 done;

                /// <summary>How many items failed. The machine went on with the other items.</summary>
                uint                 failed;

                /// <summary>The name of the first item that failed. Absent when nothing failed.</summary>
                [D(+255)] string?    failed_name;
            }
        }

        // ═════════════════════════ the connection between the page and the machine ═════════════════════════
        //
        // `Connects<Viewer, Machine>` declares a connection between two hosts: `Viewer` is its left side, `Machine` its right side.
        //
        // The connection is a conversation with rules. Its empty structs are its states: it starts in the first one, `Start`. The
        // attributes on a state say which side may send which packs in that state, and what happens after:
        //
        //   [L____________<Next, Pack>]    the left side ( the page ) sends Pack, then both sides move to the state Next
        //   [l____________<Packs>]         the left side sends any of Packs, any number of times, and the state stays
        //   [____________R<Next, Pack>]    the right side ( the machine ) sends Pack, then both sides move to Next
        //   [____________r<Packs>]         the right side sends any of Packs, and the state stays
        //
        // A capital letter moves the conversation to another state, a small letter keeps the state. `Close` as the next state
        // closes the connection. Both sides get the same generated state machine. A pack that the current state does not allow is
        // refused before it leaves, so neither side has to check the order of the messages by hand.
        //
        // Here the conversation goes like this:
        //
        //   Start      the page sends `Viewer.Hello` with the token                       -> Granting
        //   Granting   the machine answers `Machine.Welcome`                              -> Working
        //              or `Machine.Denied`                                                -> the connection closes
        //   Working    the session: both sides send their packs as often as they need, and the state stays

        /// <summary>
        /// The connection between the page and the machine. The page dials the machine over a WebSocket, or over a WebRTC data
        /// channel on the direct way. The Noise XX handshake comes first: both sides exchange their keys, and the page checks the
        /// key of the machine against the check in the line, when the line has one. After the handshake, everything is encrypted,
        /// the token too. Then the page logs in with the token, and the session starts.
        /// </summary>
        [Noise(NoiseAttribute.Pattern.XX)]
        interface Session : Connects<Viewer, Machine>
        {
            /// <summary>The start: only the page may send, and only its login, `Viewer.Hello`.</summary>
            [L____________<Granting, Viewer.Hello>/*ÿ*/]
            struct Start { }

            /// <summary>The machine checks the token: it lets the page in with `Machine.Welcome`, or refuses with `Machine.Denied`.</summary>
            [____________R<Working, Machine.Welcome>/*ÿ*/]
            [____________R<Close, Machine.Denied>/*Ā*/]
            struct Granting { }

            /// <summary>
            /// The session. The page sends the input and its requests, and the machine sends the video, the displays and the pointer.
            /// The clipboard, files and sound go both ways. The first list is what the page may send, the second is what the machine
            /// may send.
            /// </summary>
            [l____________<(Viewer.KeyEvent, Viewer.TextEvent, Viewer.MouseMove, Viewer.MouseButton, Viewer.MouseDelta, Viewer.MouseWheel, Viewer.TouchEvent, Viewer.EventTime, Viewer.Mark,
                            Viewer.ClientResolution, Viewer.VideoControl, Viewer.AudioControl, Viewer.MicrophoneControl, Viewer.SelectDisplay,
                            Viewer.VideoAck, Viewer.KeyframeRequest, Viewer.TakeControl, Viewer.ElevationRequest,
                            Viewer.PrivacyRequest, Viewer.RestartRequest, Viewer.Wake, Viewer.ClipboardFilesRequest, Viewer.DirectOffer,
                            Viewer.DropAt, Viewer.GrabSelection, Viewer.CatcherRequest,
                            Viewer.BrowseRequest, Viewer.MakeFolder, Viewer.FetchRequest, Viewer.DropInto,
                            Viewer.RenameRequest, Viewer.MoveRequest, Viewer.DeleteRequest,
                            ClipboardEvent, ClipboardFiles, AudioPacket,
                            FileTransfer.Metadata, FileTransfer.Data, FileTransfer.Done, FileTransfer.Success, FileTransfer.RequestTransfer, FileTransfer.Error)>/*ā*/]
            [____________r<(Machine.VideoPacket, Machine.VideoLayout, Machine.ActiveDisplay, Machine.CursorShape, Machine.HostCursorPosition,
                            Machine.MicrophoneError, Machine.Elevation, Machine.Audience, Machine.Privacy, Machine.Restart, Machine.DirectAnswer, Machine.DropTarget,
                            Machine.Browsed, Machine.MadeFolder, Machine.Changed,
                            ClipboardEvent, ClipboardFiles, AudioPacket,
                            FileTransfer.Metadata, FileTransfer.Data, FileTransfer.Done, FileTransfer.Success, FileTransfer.Error)>/*ÿ*/]
            struct Working { }
        }
    }
}
