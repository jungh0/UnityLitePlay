#if UNITY_EDITOR_WIN || UNITY_EDITOR_OSX
using System;
using System.Reflection;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using UnityEngine;
using UnityEditor;

namespace LitePlay {
 internal static class NativePreview {
    static EditorWindow window;
    static int res;
    #if UNITY_EDITOR_WIN
    delegate bool Visit(IntPtr h, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumThreadWindows(uint t,Visit visit,IntPtr data);
    [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern bool IsWindow(IntPtr h);
    [DllImport("user32.dll")] static extern IntPtr GetParent(IntPtr h);
    [DllImport("user32.dll")] static extern IntPtr SetParent(IntPtr h,IntPtr parent);
    [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr h,int index);
    [DllImport("user32.dll")] static extern int SetWindowLongW(IntPtr h,int index,int value);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int w,int height,uint flags);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h,out Bounds rect);
    [StructLayout(LayoutKind.Sequential)] struct Bounds { public int x,y,w,h; }
    static IntPtr handle,parent;
    static int style,lastW,lastH;
    [DllImport("LitePlayFeed")] static extern IntPtr Callback();
    [DllImport("LitePlayFeed")] static extern int BindFrame(IntPtr texture);
    [DllImport("LitePlayFeed")] static extern int Surface(out IntPtr token);
    static RenderTexture bound;
    static IntPtr callback;
    static int eventId, boundWidth, boundHeight;
    static int submittedFrame;
    static double retryAt;
    internal static long Texture {get;private set;}
    internal static void Present(){
        var frame=Frame;
        if(!Attached || !frame || !frame.IsCreated() || SystemInfo.graphicsDeviceType!=UnityEngine.Rendering.GraphicsDeviceType.Direct3D11)return;
        var changed=bound!=frame || boundWidth!=frame.width || boundHeight!=frame.height;
        double now=EditorApplication.timeSinceStartup;
        if(!changed && submittedFrame==Time.frameCount && now<retryAt)return;
        if(changed){
            if(callback==IntPtr.Zero)callback=Callback();
            eventId=BindFrame(frame.GetNativeTexturePtr());
            bound=frame;boundWidth=frame.width;boundHeight=frame.height;
        }
        int hr=Surface(out var token);
        if(hr<0)throw new Exception("GPU 공유 실패 0x"+hr.ToString("X8"));
        Texture=token.ToInt64();
        submittedFrame=Time.frameCount;
        retryAt=now+0.25;
        GL.IssuePluginEvent(callback,eventId);
    }
    static HashSet<IntPtr> Windows(){
        var items=new HashSet<IntPtr>();
        EnumThreadWindows(GetCurrentThreadId(),(h,d)=>{if(IsWindowVisible(h))items.Add(h);return true;},IntPtr.Zero);
        return items;
    }
    internal static bool Attached => window && handle!=IntPtr.Zero && IsWindow(parent) && GetParent(handle)==parent;
    #else
    internal static bool Attached => window;
    internal static bool UserClosed => !ReferenceEquals(window,null) && !window;
    internal static long Texture => 0;
    internal static void Present(){}
    internal static void Fit(){}
    #endif
    static RenderTexture Frame => window ? window.GetType().GetField("m_RenderTexture",BindingFlags.NonPublic|BindingFlags.Instance)?.GetValue(window) as RenderTexture : null;
    internal static int Width => Frame ? Frame.width : 0;
    internal static int Height => Frame ? Frame.height : 0;
    internal static void SaveFrame(string path){
        var frame=Frame;
        if(!frame || !frame.IsCreated())throw new InvalidOperationException("아직 표시할 프레임이 없습니다.");
        var previous=RenderTexture.active;
        var pixels=new Texture2D(frame.width,frame.height,TextureFormat.RGB24,false);
        try{
            RenderTexture.active=frame;
            pixels.ReadPixels(new Rect(0,0,frame.width,frame.height),0,0,false);
            pixels.Apply(false);
            System.IO.File.WriteAllBytes(path,pixels.EncodeToPNG());
        }finally{
            RenderTexture.active=previous;
            UnityEngine.Object.DestroyImmediate(pixels);
        }
    }
    internal static void Close(){
        #if UNITY_EDITOR_WIN
        if(eventId!=0){BindFrame(IntPtr.Zero);eventId=0;bound=null;Texture=0;}
        if(handle!=IntPtr.Zero && IsWindow(handle)){
            SetWindowPos(handle,IntPtr.Zero,0,0,0,0,0x97);
            SetParent(handle,IntPtr.Zero);
            SetWindowLongW(handle,-16,style);
        }
        handle=parent=IntPtr.Zero;
        lastW=lastH=0;
        #endif
        res=0;
        if(window)window.Close();
        window=null;
    }
    #if UNITY_EDITOR_WIN
    internal static void Fit(){
        if(!Attached){if(window)Close();return;}
        if(!GetClientRect(parent,out var r)||r.w<1||r.h<1)return;
        if(lastW==r.w&&lastH==r.h)return;
        lastW=r.w;lastH=r.h;
        SetWindowPos(handle,IntPtr.Zero,0,0,r.w,r.h,0x70);
        window.Repaint();
    }
    #endif
    internal static void Open(long target,int width,int serverPid){
        var type=typeof(EditorWindow).Assembly.GetType("UnityEditor.GameView",true);
        #if UNITY_EDITOR_WIN
        var root=new IntPtr(target);
        GetWindowThreadProcessId(root,out uint pid);
        if(!IsWindow(root)||pid!=serverPid||pid==0)throw new Exception("LitePlay 창 연결 실패");
        if(!Attached || root!=parent){
            Close();
            var before=Windows();
            window=(EditorWindow)ScriptableObject.CreateInstance(type);
            window.position=new Rect(100,100,800,480);
            type.GetProperty("showToolbar",BindingFlags.Public|BindingFlags.NonPublic|BindingFlags.Instance)?.GetSetMethod(true)?.Invoke(window,new object[]{false});
            // ShowPopup() defaults to giveFocus=true. Fail closed on unsupported Unity versions.
            var popup=typeof(EditorWindow).GetMethod("ShowPopupWithMode",BindingFlags.Instance|BindingFlags.NonPublic);
            if(popup==null)throw new NotSupportedException("이 Unity 버전에서 포커스 없는 창을 지원하지 않습니다.");
            var mode=Enum.Parse(popup.GetParameters()[0].ParameterType,"PopupMenu");
            popup.Invoke(window,new object[]{mode,false});
            var added=Windows();added.ExceptWith(before);
            if(added.Count!=1)throw new Exception("Game View 창 식별 실패 ("+added.Count+")");
            foreach(var h in added)handle=h;
            parent=root;
            style=GetWindowLongW(handle,-16);
            SetWindowLongW(handle,-16,(style & ~unchecked((int)0x80CF0000)) | 0x44000000);
            SetParent(handle,parent);
            if(!Attached)throw new Exception("Unity 창을 붙이지 못했습니다.");
        }
        #else
        // Keep input, focus and rendering in the Editor process on macOS.
        if(!window){
            window=(EditorWindow)ScriptableObject.CreateInstance(type);
            window.position=new Rect(100,100,800,480);
            window.ShowUtility();
            res=0;
        }
        #endif
        if(res!=width){
            res=width;
            var setter=type.GetMethod("SetCustomResolution",BindingFlags.Instance|BindingFlags.NonPublic);
            if(setter==null)throw new Exception("지원하지 않는 Unity 버전");
            setter.Invoke(window,new object[]{new Vector2(width,3000-width),"LitePlay "+width+"x"+(3000-width)});
        }
        Fit();

        window.Repaint();
    }
 }
}
#endif
