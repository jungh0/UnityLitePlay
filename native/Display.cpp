#include <d3d11.h>
#include <dxgi1_2.h>
#include <dcomp.h>
#include <wrl/client.h>
#include <atomic>
#include <thread>
#include <mutex>
#include <memory>
using Microsoft::WRL::ComPtr;
#define API extern "C"
#define TRY(expr) if(HRESULT hr=(expr);FAILED(hr))return hr
struct Display {
    ComPtr<ID3D11Device> dev;
    ComPtr<ID3D11DeviceContext> ctx;
    ComPtr<ID3D11Texture2D> source,buffer;
    ComPtr<IDXGIKeyedMutex> key;
    ComPtr<IDCompositionDevice> comp;
    ComPtr<IDCompositionTarget> target;
    ComPtr<IDCompositionVisual> visual;
    ComPtr<IDXGISwapChain1> swap;
    D3D11_TEXTURE2D_DESC desc{};
    std::atomic<bool> running{true};
    std::atomic<HRESULT> result{S_OK};
    std::atomic<int> frames{0};
    std::thread worker;
    std::mutex guard;

    HRESULT init(HWND hwnd,HANDLE token){
        ComPtr<IDXGIFactory2> factory;
        TRY(CreateDXGIFactory1(IID_PPV_ARGS(&factory)));
        for(UINT i=0;;i++){
            ComPtr<IDXGIAdapter1> adapter;
            if(FAILED(factory->EnumAdapters1(i,&adapter)))return DXGI_ERROR_NOT_FOUND;
            if(FAILED(D3D11CreateDevice(adapter.Get(),D3D_DRIVER_TYPE_UNKNOWN,nullptr,D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                nullptr,0,D3D11_SDK_VERSION,&dev,nullptr,&ctx)))continue;
            if(SUCCEEDED(dev->OpenSharedResource(token,IID_PPV_ARGS(&source))))break;
        }
        TRY(source.As(&key));
        source->GetDesc(&desc);
        DXGI_SWAP_CHAIN_DESC1 d{};
        d.Format=desc.Format;d.Width=desc.Width;d.Height=desc.Height;
        d.BufferCount=2;d.SampleDesc.Count=1;d.BufferUsage=DXGI_USAGE_RENDER_TARGET_OUTPUT;
        d.SwapEffect=DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;d.AlphaMode=DXGI_ALPHA_MODE_IGNORE;
        TRY(factory->CreateSwapChainForComposition(dev.Get(),&d,nullptr,&swap));
        TRY(swap->GetBuffer(0,IID_PPV_ARGS(&buffer)));
        ComPtr<IDXGIDevice> dxgi;
        TRY(dev.As(&dxgi));
        TRY(DCompositionCreateDevice(dxgi.Get(),IID_PPV_ARGS(&comp)));
        // Above native children; the visual does not participate in input hit testing.
        TRY(comp->CreateTargetForHwnd(hwnd,TRUE,&target));
        TRY(comp->CreateVisual(&visual));
        TRY(visual->SetContent(swap.Get()));
        TRY(target->SetRoot(visual.Get()));
        worker=std::thread([this]{pump();});
        return S_OK;
    }
    void pump(){
        while(running){
            HRESULT hr=key->AcquireSync(1,16);
            if(hr==WAIT_TIMEOUT)continue;
            if(hr!=S_OK){result=E_FAIL;return;}
            std::lock_guard lock(guard);
            ctx->CopyResource(buffer.Get(),source.Get());
            ctx->Flush();
            hr=key->ReleaseSync(0);
            if(SUCCEEDED(hr))hr=swap->Present(0,0);
            if(FAILED(hr)){result=hr;return;}
            result=hr;
            ++frames;
        }
    }
    ~Display(){
        running=false;
        if(worker.joinable())worker.join();
        if(target){target->SetRoot(nullptr);comp->Commit();}
    }
};
API HRESULT OpenView(HWND hwnd,HANDLE token,Display** out){
    auto p=std::make_unique<Display>();
    TRY(p->init(hwnd,token));
    *out=p.release();return S_OK;
}
API HRESULT ResizeView(Display* p,int w,int h,int* count){
    *count=p->frames.load();
    D2D_MATRIX_3X2_F m={float(w)/p->desc.Width,0,0,float(h)/p->desc.Height,0,0};
    TRY(p->visual->SetTransform(m));
    TRY(p->comp->Commit());
    return p->result.load();
}
API void CloseView(Display* p){delete p;}

// Keep the live Unity HWND as the input surface. The webview is its sibling.
API HWND CreateStage(HWND root) {
    return CreateWindowExW(0,L"STATIC",L"",WS_CHILD|WS_CLIPCHILDREN|WS_CLIPSIBLINGS|SS_BLACKRECT,
        0,0,1,1,root,nullptr,GetModuleHandle(nullptr),nullptr);
}
API void PositionStage(HWND host,int x,int y,int w,int h) {
    const bool visible=w>0 && h>0;
    HWND root=GetParent(host);
    for(HWND child=GetWindow(root,GW_CHILD);child;child=GetWindow(child,GW_HWNDNEXT)){
        if(child==host)continue;
        wchar_t cls[128]{};
        GetClassNameW(child,cls,128);
        if(wcscmp(cls,L"WRY_WEBVIEW")!=0 && wcsncmp(cls,L"Chrome_WidgetWin",16)!=0)continue;
        if(!visible){SetWindowRgn(child,nullptr,TRUE);continue;}
        POINT pt{x,y};
        MapWindowPoints(root,child,&pt,1);
        HRGN region=CreateRectRgn(0,0,65535,65535);
        HRGN cut=CreateRectRgn(pt.x,pt.y,pt.x+w,pt.y+h);
        if(!CombineRgn(region,region,cut,RGN_DIFF)||!SetWindowRgn(child,region,TRUE))DeleteObject(region);
        DeleteObject(cut);
    }
    if(visible)SetWindowPos(host,HWND_TOP,x,y,w,h,SWP_NOACTIVATE|SWP_SHOWWINDOW);
    else ShowWindow(host,SW_HIDE);
}
API bool StageOccupied(HWND host) {return GetWindow(host,GW_CHILD)!=nullptr;}

// Mark the editor HWND itself so a new LitePlay can recover it after a crash.
// The embedded Game View is a child of the stage, never a top-level candidate.
namespace {
constexpr auto hiddenKey = L"LitePlay.HiddenEditor.1";
struct EditorSearch {
    DWORD pid;
    HWND main = nullptr;
    HWND hidden = nullptr;
    bool ambiguous = false;
};

BOOL CALLBACK findEditor(HWND window, LPARAM data) {
    auto& search = *reinterpret_cast<EditorSearch*>(data);
    DWORD pid = 0;
    GetWindowThreadProcessId(window, &pid);
    if (pid != search.pid || GetWindow(window, GW_OWNER)) return TRUE;
    wchar_t cls[64]{};
    GetClassNameW(window, cls, 64);
    if (wcscmp(cls, L"UnityContainerWndClass")) return TRUE;
    if (GetPropW(window, hiddenKey)) {
        search.hidden = window;
        return FALSE;
    }
    if (!IsWindowVisible(window)) return TRUE;
    wchar_t title[1024]{};
    GetWindowTextW(window, title, 1024);
    if (!wcsstr(title, L" - Unity ")) return TRUE;
    if (search.main) search.ambiguous = true;
    search.main = window;
    return TRUE;
}

bool restoreEditor(HWND window) {
    if (!ShowWindowAsync(window, SW_SHOWNOACTIVATE)) return false;
    RemovePropW(window, hiddenKey);
    return true;
}

BOOL CALLBACK restoreMarked(HWND window, LPARAM) {
    if (GetPropW(window, hiddenKey)) {
        wchar_t cls[64]{};
        GetClassNameW(window, cls, 64);
        if (!wcscmp(cls, L"UnityContainerWndClass")) restoreEditor(window);
    }
    return TRUE;
}
}

// mode -1 queries, 0 shows, 1 hides. Never activate another application's window.
API int EditorVisibility(DWORD pid, int mode) {
    if (!pid) return -1;
    EditorSearch search{pid};
    EnumWindows(findEditor, reinterpret_cast<LPARAM>(&search));
    if (search.hidden) {
        if (mode == 0) return restoreEditor(search.hidden) ? 0 : -2;
        if (mode == 1 && !ShowWindowAsync(search.hidden, SW_HIDE)) return -2;
        return 1;
    }
    if (!search.main || search.ambiguous) return -1;
    if (mode != 1) return 0;
    if (!IsWindowEnabled(search.main)) return -3;
    if (!SetPropW(search.main, hiddenKey, reinterpret_cast<HANDLE>(1))) return -2;
    if (!ShowWindowAsync(search.main, SW_HIDE)) {
        RemovePropW(search.main, hiddenKey);
        return -2;
    }
    return 1;
}

API void RestoreEditors() { EnumWindows(restoreMarked, 0); }
