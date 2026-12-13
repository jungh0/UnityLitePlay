#if UNITY_EDITOR_WIN || UNITY_EDITOR_OSX
using System;
using System.Collections.Concurrent;
using System.IO;
#if UNITY_EDITOR_WIN
using System.IO.Pipes;
#else
using System.Net.Sockets;
#endif
using System.Threading;
using System.Threading.Tasks;
using System.Runtime.InteropServices;
using UnityEditor;
using UnityEngine;
using UnityEngine.SceneManagement;

namespace LitePlay {
 [InitializeOnLoad] internal static class Bridge {
    [Serializable] class Packet {
        public string type,path,version,scene,status,level,message,packageVersion;
        public int fps,width,height,pid;
        public long target,texture;
        public bool attached,canUpdate;
    }
    #if UNITY_EDITOR_WIN
    [DllImport("kernel32.dll")] static extern bool GetNamedPipeServerProcessId(IntPtr pipe,out int pid);
    #endif
    static readonly ConcurrentQueue<string> inbox=new ConcurrentQueue<string>();
    static readonly ConcurrentQueue<string> outbox=new ConcurrentQueue<string>();
    static readonly SemaphoreSlim signal=new SemaphoreSlim(0);
    static volatile bool quit,online;
    static volatile int serverPid;
    static Stream pipe;
    static readonly string home=Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
    static double report;
    static long target;
    static int width=1920;
    static bool leaving, restartPending;
    static string hello;
    const string GitPrefix="https://github.com/jungh0/UnityLitePlay.git?path=/unity-package#v";
    static UnityEditor.PackageManager.PackageInfo package;
    static UnityEditor.PackageManager.Requests.AddRequest update;
    static string requestedVersion;
    static bool OfficialGit => package!=null && package.isDirectDependency &&
        package.source==UnityEditor.PackageManager.PackageSource.Git &&
        package.packageId=="local.liteplay@"+GitPrefix+package.version;
    static void UpdatePackage(string version){
        try {
            if(!OfficialGit || update!=null || EditorApplication.isCompiling || EditorApplication.isUpdating ||
                EditorApplication.isPlayingOrWillChangePlaymode || EditorApplication.isPlaying)
                throw new InvalidOperationException("Unity가 준비된 뒤 공식 Git 패키지에서 다시 시도하세요.");
            if(!Version.TryParse(version,out var next) || next.ToString(3)!=version ||
                !Version.TryParse(package.version,out var current) || next<=current)
                throw new InvalidOperationException("업데이트 버전을 확인하세요.");
            requestedVersion=version;
            update=UnityEditor.PackageManager.Client.Add(GitPrefix+version);
        }catch(Exception e){Send(new Packet{type="updateError",message=e.GetBaseException().Message});}
    }
    static void CheckPackage(){
        if(package==null)package=UnityEditor.PackageManager.PackageInfo.FindForAssembly(typeof(Bridge).Assembly);
        if(update==null || !update.IsCompleted)return;
        var done=update;
        update=null;
        if(done.Status!=UnityEditor.PackageManager.StatusCode.Success || done.Result?.version!=requestedVersion){
            Send(new Packet{type="updateError",message=done.Error?.message??"패키지 버전을 확인하세요."});
            return;
        }
        package=done.Result;
        report=0;
    }
    static Bridge(){
        hello=JsonUtility.ToJson(new Packet{type="hello",pid=System.Diagnostics.Process.GetCurrentProcess().Id,path=Directory.GetParent(Application.dataPath).FullName,version=Application.unityVersion});
        EditorApplication.update+=Tick;
        #if UNITY_EDITOR_WIN
        EditorApplication.quitting+=PlayFocus.Restore;
        #endif
        EditorApplication.quitting+=Shutdown;
        AssemblyReloadEvents.beforeAssemblyReload+=Shutdown;
        EditorApplication.playModeStateChanged+=state=>{
            leaving=state==PlayModeStateChange.ExitingPlayMode;
            #if UNITY_EDITOR_WIN
            if(state==PlayModeStateChange.EnteredPlayMode || state==PlayModeStateChange.EnteredEditMode)
                PlayFocus.Restore();
            #endif

            if(state==PlayModeStateChange.EnteredEditMode && SessionState.GetBool("LitePlay.Restart",false)){
                SessionState.EraseBool("LitePlay.Restart");
                restartPending=true;
            }
        };
        Application.logMessageReceived+=(msg,trace,kind)=>{if(online)Send(new Packet{type="log",level=kind.ToString(),message=msg.Substring(0,Math.Min(msg.Length,2048))});};
        Task.Run(Connect);
    }
    static void StartPlay(){
        if(EditorApplication.isPlayingOrWillChangePlaymode)return;
        #if UNITY_EDITOR_WIN
        try{
            PlayFocus.Prepare();
            EditorApplication.isPlaying=true;
        }catch(Exception e){
            PlayFocus.Restore();
            Send(new Packet{type="error",message=e.GetBaseException().Message});
        }
        #else
        EditorApplication.isPlaying=true;
        #endif
    }
    static void Shutdown(){quit=true;NativePreview.Close();pipe?.Dispose();signal.Release();}
    static async Task Connect(){
        while(!quit){
            try{
                #if UNITY_EDITOR_WIN
                using(var client=new NamedPipeClientStream(".","LitePlay.Desktop.2",PipeDirection.InOut,PipeOptions.Asynchronous)){
                    pipe=client;
                    client.Connect(700);
                    if(!GetNamedPipeServerProcessId(client.SafePipeHandle.DangerousGetHandle(),out var pid))throw new IOException();
                    serverPid=pid;
                #else
                using(var socket=new Socket(AddressFamily.Unix,SocketType.Stream,ProtocolType.Unspecified)){
                    socket.Connect(new UnixDomainSocketEndPoint(Path.Combine(home,".LitePlay","desktop.sock")));
                    using var client=new NetworkStream(socket);
                    pipe=client;
                    serverPid=0;
                #endif
                    var reader=new StreamReader(client);
                    var writer=new StreamWriter(client,new System.Text.UTF8Encoding(false)){AutoFlush=true};
                    await writer.WriteLineAsync(hello);
                    online=true;
                    using(var cancel=new CancellationTokenSource()){
                        var sending=Pump(writer,cancel.Token);
                        try{
                            while(!quit){
                                var line=await reader.ReadLineAsync();
                                if(line==null)break;
                                inbox.Enqueue(line);
                            }
                        }finally{online=false;cancel.Cancel();try{await sending;}catch{}}
                    }
                }
            }catch(Exception){}
            online=false;
            inbox.Enqueue("{\"type\":\"detach\"}");
            while(outbox.TryDequeue(out _)){}
            if(!quit)await Task.Delay(1300);
        }
    }
    static async Task Pump(StreamWriter writer,CancellationToken token){
        while(!token.IsCancellationRequested){
            await signal.WaitAsync(token);
            if(outbox.TryDequeue(out var json))await writer.WriteLineAsync(json);
        }
    }
    static void Send(Packet p){
        if(!online||outbox.Count>300)return;
        outbox.Enqueue(JsonUtility.ToJson(p));signal.Release();
    }
    static void Tick(){
        try{
            CheckPackage();
            if(restartPending && !EditorApplication.isPlayingOrWillChangePlaymode){
                restartPending=false;
                StartPlay();
            }
            while(inbox.TryDequeue(out var json)){
                var m=JsonUtility.FromJson<Packet>(json);
                switch(m.type){
                    case "attach":target=m.target;width=m.width==1080?1080:1920;break;
                    case "detach":target=0;NativePreview.Close();break;
                    case "play":StartPlay();break;
                    case "stop":restartPending=false;SessionState.EraseBool("LitePlay.Restart");target=0;EditorApplication.isPlaying=false;break;
                    case "restart":if(EditorApplication.isPlaying){SessionState.SetBool("LitePlay.Restart",true);EditorApplication.isPlaying=false;}else StartPlay();break;
                    case "pause":EditorApplication.isPaused=true;break;
                    case "resume":EditorApplication.isPaused=false;break;
                    case "step":EditorApplication.Step();break;
                    case "refresh":AssetDatabase.Refresh();break;
                    case "updatePackage":UpdatePackage(m.version);break;
                    case "shot":
                        var pictures=Environment.GetFolderPath(Environment.SpecialFolder.MyPictures);
                        if(string.IsNullOrEmpty(pictures))pictures=Path.Combine(home,"Pictures");
                        var filename=Path.Combine(pictures,"LitePlay-"+DateTime.Now.ToString("yyyyMMdd-HHmmss-fff")+".png");
                        try{
                            Directory.CreateDirectory(Path.GetDirectoryName(filename));
                            NativePreview.SaveFrame(filename);
                            Send(new Packet{type="log",level="Log",message=filename});
                        }catch(Exception e){Send(new Packet{type="error",message=e.Message});}
                        break;
                }
                if(!leaving && m.type=="attach" && Application.isPlaying)NativePreview.Open(target,width,serverPid);
            }
            if(leaving || !Application.isPlaying)NativePreview.Close();
            if(!leaving&&online&&target!=0&&Application.isPlaying&&EditorApplication.isPlayingOrWillChangePlaymode){
                #if UNITY_EDITOR_OSX
                if(NativePreview.UserClosed)target=0;
                #endif
                if(target!=0&&!NativePreview.Attached)NativePreview.Open(target,width,serverPid);
                else NativePreview.Fit();
                long previous=NativePreview.Texture;
                NativePreview.Present();
                if(previous!=NativePreview.Texture)report=0;
            }
        }catch(Exception e){
            target=0;NativePreview.Close();Send(new Packet{type="error",message=e.GetBaseException().Message});
        }
        if(!online||EditorApplication.timeSinceStartup<report)return;
        report=EditorApplication.timeSinceStartup+0.5;
        Send(new Packet{type="state",packageVersion=package?.version,canUpdate=OfficialGit,texture=NativePreview.Texture,attached=NativePreview.Attached,scene=SceneManager.GetActiveScene().name,width=NativePreview.Width,height=NativePreview.Height,
            status=EditorApplication.isCompiling?"compiling":!EditorApplication.isPlaying?"ready":EditorApplication.isPaused?"paused":"playing",
            fps=EditorApplication.isPlaying&&!EditorApplication.isPaused?Mathf.RoundToInt(1/Mathf.Max(.001f,Time.smoothDeltaTime)):0});
    }
 }
}
#endif
