#include <d3d11.h>
#include <wrl/client.h>
#include <mutex>
using Microsoft::WRL::ComPtr;
#define API extern "C" __declspec(dllexport)
#define TRY(expr) if (HRESULT hr=(expr); FAILED(hr)) return hr

// Only the Unity render callback touches the immediate context.
static std::mutex gate;
static ComPtr<ID3D11Texture2D> source, shared;
static ComPtr<IDXGIKeyedMutex> syncKey;
static HANDLE token;
static HRESULT status;
static int generation;

static HRESULT copyFrame(){
    ComPtr<ID3D11Device> dev;
    source->GetDevice(&dev);
    if(!shared){
        D3D11_TEXTURE2D_DESC d;
        source->GetDesc(&d);
        switch(d.Format){
        case DXGI_FORMAT_R8G8B8A8_TYPELESS:
        case DXGI_FORMAT_R8G8B8A8_UNORM_SRGB:
        case DXGI_FORMAT_R8G8B8A8_UNORM: d.Format=DXGI_FORMAT_R8G8B8A8_UNORM;break;
        case DXGI_FORMAT_B8G8R8A8_TYPELESS:
        case DXGI_FORMAT_B8G8R8A8_UNORM_SRGB:
        case DXGI_FORMAT_B8G8R8A8_UNORM: d.Format=DXGI_FORMAT_B8G8R8A8_UNORM;break;
        default:return DXGI_ERROR_UNSUPPORTED;
        }
        if(d.SampleDesc.Count!=1 || d.MipLevels!=1 || d.ArraySize!=1)return E_INVALIDARG;
        d.BindFlags=D3D11_BIND_SHADER_RESOURCE|D3D11_BIND_RENDER_TARGET;
        d.MiscFlags=D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX;
        ComPtr<ID3D11Texture2D> texture;
        TRY(dev->CreateTexture2D(&d,nullptr,&texture));
        ComPtr<IDXGIResource> resource;
        TRY(texture.As(&resource));
        TRY(texture.As(&syncKey));
        TRY(resource->GetSharedHandle(&token));
        shared=texture;
    }
    HRESULT hr=syncKey->AcquireSync(0,0);
    if(hr==WAIT_TIMEOUT)return S_OK;
    if(hr!=S_OK)return E_FAIL;
    ComPtr<ID3D11DeviceContext> ctx;
    dev->GetImmediateContext(&ctx);
    ctx->CopyResource(shared.Get(),source.Get());
    ctx->Flush();
    return syncKey->ReleaseSync(1);
}
static void __stdcall render(int id){
    std::lock_guard lock(gate);
    if(id==generation && source && SUCCEEDED(status))status=copyFrame();
}
API void* Callback(){return reinterpret_cast<void*>(&render);}
API int BindFrame(ID3D11Texture2D* frame){
    std::lock_guard lock(gate);
    source=frame;shared.Reset();syncKey.Reset();token=nullptr;status=S_OK;
    return ++generation;
}
API HRESULT Surface(HANDLE* result){
    std::lock_guard lock(gate);
    *result=token;
    return status;
}
