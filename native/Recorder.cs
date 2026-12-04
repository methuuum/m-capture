using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Globalization;
using System.Threading;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using System.Web.Script.Serialization;
using ScreenRecorderLib;

// Private process protocol: one JSON event per stdout line, control commands on stdin.
internal static class Program {
    static readonly object OutputLock = new object();
    static readonly JavaScriptSerializer Json = new JavaScriptSerializer();
    static readonly ManualResetEvent Done = new ManualResetEvent(false);
    static int exitCode = 1;
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr context);
    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IDeviceEnumerator {
        [PreserveSig] int EnumAudioEndpoints(int flow,int mask,out IntPtr devices);
        [PreserveSig] int GetDefaultAudioEndpoint(int flow,int role,out IDevice device);
    }
    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IDevice {
        [PreserveSig] int Activate(ref Guid iid,int ctx,IntPtr parameters,[MarshalAs(UnmanagedType.IUnknown)] out object instance);
    }
    [ComImport, Guid("C02216F6-8C67-4B5B-9D00-D008E73E0064"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IMeter {
        [PreserveSig] int GetPeakValue(out float value);
    }
    static IMeter GetMeter(IDeviceEnumerator e,int flow){
        IDevice device; if(e.GetDefaultAudioEndpoint(flow,0,out device)!=0)return null;
        try{Guid iid=typeof(IMeter).GUID;object value;return device.Activate(ref iid,23,IntPtr.Zero,out value)==0?(IMeter)value:null;}finally{Marshal.ReleaseComObject(device);}
    }
    static double? Peak(IMeter m){float value;return m!=null&&m.GetPeakValue(out value)==0?(double?)value:null;}
    static void MeterLoop(bool mic,bool audio){
        IDeviceEnumerator e=null;IMeter input=null,output=null;
        try{e=(IDeviceEnumerator)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")));if(mic)input=GetMeter(e,1);if(audio)output=GetMeter(e,0);while(!Done.WaitOne(200)){Emit(new {state="meters",mic=Peak(input),audio=Peak(output)});}}
        catch{ /* Device metering is optional; never interrupt a recording. */ }
        finally{if(input!=null)Marshal.ReleaseComObject(input);if(output!=null)Marshal.ReleaseComObject(output);if(e!=null)Marshal.ReleaseComObject(e);}
    }
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int Left,Top,Right,Bottom; }
    static void Emit(object data) { lock(OutputLock) { Console.WriteLine(Json.Serialize(data)); Console.Out.Flush(); } }
    static void Error(string message) { Emit(new { state="error", message=message }); }
    [STAThread] static int Main(string[] args) {
        Console.OutputEncoding = new UTF8Encoding(false); Console.InputEncoding = new UTF8Encoding(false);
        try {
            try { if(!SetProcessDpiAwarenessContext(new IntPtr(-4)))SetProcessDPIAware(); } catch(EntryPointNotFoundException){SetProcessDPIAware();}
            if (args.Length == 1 && args[0] == "sources") {
                var displays = Screen.AllScreens.OrderByDescending(s=>s.Primary).Select(s=>new { id=s.DeviceName, name=s.DeviceName, x=s.Bounds.X, y=s.Bounds.Y, width=s.Bounds.Width, height=s.Bounds.Height, primary=s.Primary }).ToArray();
                var windows = Recorder.GetWindows().Where(w=>!string.IsNullOrWhiteSpace(w.Title)).Select(w=>new { id=w.Handle.ToInt64().ToString(CultureInfo.InvariantCulture), name=w.Title }).ToArray();
                Emit(new { displays=displays, windows=windows }); return 0;
            }
            if (args.Length != 11 || args[0]!="record") throw new ArgumentException("Invalid recorder arguments");
            string kind=args[1], id=args[2], destination=Path.GetFullPath(args[3]);
            int height=int.Parse(args[4]), fps=int.Parse(args[5]); bool cursor=args[6]=="1", mic=args[7]=="1", audio=args[8]=="1";
            float micGain=int.Parse(args[9])/100f, audioGain=int.Parse(args[10])/100f;
            if (!new[]{720,1080,1440,2160}.Contains(height) || !new[]{30,60}.Contains(fps)) throw new ArgumentException("Invalid quality settings");
            if (Path.GetExtension(destination).ToLowerInvariant()!=".mp4") throw new ArgumentException("Select an MP4 destination");
            RecordingSourceBase source; int sw,sh;
            if(kind=="display") {
                var screen=Screen.AllScreens.FirstOrDefault(s=>s.DeviceName==id); if(screen==null) throw new Exception("Display disconnected");
                source=new DisplayRecordingSource(id) { RecorderApi=RecorderApi.WindowsGraphicsCapture, IsCursorCaptureEnabled=cursor };
                sw=screen.Bounds.Width;sh=screen.Bounds.Height;
            } else if(kind=="window") {
                var window=Recorder.GetWindows().FirstOrDefault(w=>w.Handle.ToInt64().ToString(CultureInfo.InvariantCulture)==id);
                Rect rect; if(window==null || !GetWindowRect(window.Handle,out rect)) throw new Exception("Window is no longer available");
                source=new WindowRecordingSource(window.Handle) { IsCursorCaptureEnabled=cursor }; sw=rect.Right-rect.Left;sh=rect.Bottom-rect.Top;
            } else throw new ArgumentException("Unknown source");
            if(sw<2||sh<2) throw new Exception("Source has no visible dimensions");
            double scale=Math.Min(1.0,Math.Min((double)height/sh,(height*16.0/9.0)/sw));
            int outW=Math.Max(2,((int)(sw*scale)/2)*2),outH=Math.Max(2,((int)(sh*scale)/2)*2);
            string partial=Path.Combine(Path.GetDirectoryName(destination),".M-Capture-"+Guid.NewGuid().ToString("N")+".partial.mp4");
            var opts=new RecorderOptions { SourceOptions=new SourceOptions(), OutputOptions=new OutputOptions { RecorderMode=RecorderMode.Video, OutputFrameSize=new ScreenSize(outW,outH),Stretch=StretchMode.Uniform }, VideoEncoderOptions=new VideoEncoderOptions { Framerate=fps,IsFixedFramerate=true,IsHardwareEncodingEnabled=true,Bitrate=Math.Max(2000000,Math.Min(35000000,outW*outH*fps/8)),IsMp4FastStartEnabled=true }, AudioOptions=new AudioOptions { IsAudioEnabled=mic||audio,IsInputDeviceEnabled=mic,IsOutputDeviceEnabled=audio,InputVolume=micGain,OutputVolume=audioGain,Bitrate=AudioBitrate.bitrate_192kbps,Channels=AudioChannels.Stereo },MouseOptions=new MouseOptions { IsMousePointerEnabled=cursor,IsMouseClicksDetected=false } };
            opts.SourceOptions.RecordingSources.Add(source);
            using(var rec=Recorder.CreateRecorder(opts)) {
                rec.OnStatusChanged+=(s,e)=>{ if(e.Status==RecorderStatus.Recording) Emit(new {state="recording",width=outW,height=outH,fps=fps}); else if(e.Status==RecorderStatus.Paused) Emit(new {state="paused"}); else if(e.Status==RecorderStatus.Finishing) Emit(new {state="finishing"}); };
                rec.OnRecordingFailed+=(s,e)=>{ Error(e.Error+". Partial file (if created): "+partial); Done.Set(); };
                rec.OnRecordingComplete+=(s,e)=>{try { if(File.Exists(destination)) File.Replace(partial,destination,null); else File.Move(partial,destination); exitCode=0; Emit(new {state="saved",path=destination}); } catch(Exception ex){Error(ex.Message+". Recording retained at: "+partial);} finally{Done.Set();} };
                rec.Record(partial);
                var input=new Thread(()=>{try {while(!Done.WaitOne(0)){string line=Console.ReadLine(); if(line==null||line=="stop"){rec.Stop();return;} if(line=="pause")rec.Pause();else if(line=="resume")rec.Resume();else if(line.StartsWith("gain ")){var parts=line.Split(' '); if(parts.Length==3)rec.GetDynamicOptionsBuilder().SetDynamicAudioOptions(new DynamicAudioOptions { InputVolume=int.Parse(parts[1])/100f,OutputVolume=int.Parse(parts[2])/100f }).Apply();}}}catch(Exception ex){Emit(new {state="warning",message=ex.Message});try{rec.Stop();}catch{Done.Set();}}}); input.IsBackground=true;input.Start();var meters=new Thread(()=>MeterLoop(mic,audio));meters.IsBackground=true;meters.Start();Done.WaitOne();
            }
            return exitCode;
        }catch(Exception ex){Error(ex.Message);return 1;}
    }
}
