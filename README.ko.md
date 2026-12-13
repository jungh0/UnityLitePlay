# LitePlay

[English](README.md) · [실행 화면](docs/media/input-lab.png) · [보안 신고](SECURITY.md)

**0.2.0 프리뷰** · Windows x64 · macOS 실험 버전

**LitePlay는 AI와 함께 여러 Unity 프로젝트를 동시에 개발할 때, 한 창에서 프로젝트를 오가며 작업 결과를 확인할 수 있도록 만든 데스크톱 앱입니다.**

프로젝트마다 Unity 에디터를 열어 두면 AI가 코드를 수정할 때마다 해당 창을 찾아 컴파일이 끝났는지 확인하고, 게임을 실행하고, 콘솔을 살펴봐야 합니다. 프로젝트가 늘어날수록 창을 찾고 정리하는 데 드는 시간도 길어집니다.

Windows에서는 각 프로젝트 탭의 **눈 아이콘**을 눌러 Unity 메인 창을 모두 숨길 수 있습니다. 에디터는 백그라운드에서 계속 실행됩니다. 이제 LitePlay에서 탭만 바꿔 가며 컴파일 상태와 콘솔 로그를 확인하고, 씬을 재생하거나 일시 정지할 수 있습니다.

게임 조작에는 Unity의 **네이티브 Game View**를 사용합니다. Windows에서는 실제 Game View를 LitePlay 안에 배치하고 마우스와 키보드 입력을 직접 전달합니다. 화면을 영상으로 인코딩하거나 스트리밍하지 않습니다. macOS 실험 버전에서는 별도의 Game View 창에서 게임을 조작합니다.

**처음에는 PC에 앱을 한 번, 사용할 Unity 프로젝트마다 패키지를 한 번 설치하세요.** 이후에는 Unity에서 프로젝트를 열고 LitePlay를 실행하면 됩니다. Unity 에디터는 게임을 실행하는 동안 켜 두세요.

[설치](#github에서-설치) · [첫 재생](#첫-재생) · [버튼 안내](#화면과-버튼) · [문제 해결](#문제-해결) · [업데이트](#업데이트와-제거) · [샘플](#샘플로-바로-디버깅)

![Windows에서 클릭으로 궤도 중심을 이동하고 스페이스로 회전 방향을 바꾸는 샘플](docs/media/demo.gif)

## GitHub에서 설치

### 1. 데스크톱 앱 실행

| 환경 | 다운로드 | 실행 방법 |
| --- | --- | --- |
| Windows x64 | [Windows ZIP](https://github.com/jungh0/UnityLitePlay/releases/download/v0.2.0/LitePlay-0.2.0-win-x64.zip) · [SHA-256](https://github.com/jungh0/UnityLitePlay/releases/download/v0.2.0/LitePlay-0.2.0-win-x64.zip.sha256) | WebView2 Runtime이 필요합니다. 압축을 풀고 `Start.cmd`를 실행합니다. |
| Apple Silicon Mac | [macOS ZIP](https://github.com/jungh0/UnityLitePlay/releases/download/v0.2.0/LitePlay-0.2.0-macos-arm64.zip) · [SHA-256](https://github.com/jungh0/UnityLitePlay/releases/download/v0.2.0/LitePlay-0.2.0-macos-arm64.zip.sha256) | 압축을 풀고 `app/LitePlay.app`을 실행합니다. 별도 Game View를 사용하는 실험 버전입니다. |

[릴리스 페이지](https://github.com/jungh0/UnityLitePlay/releases/tag/v0.2.0)에서 받을 때는 운영체제 이름이 들어간 ZIP을 선택하세요. **Source code**는 직접 빌드할 때 쓰는 소스입니다. 배포 ZIP은 폴더 구조를 유지한 채 전부 풀어 주세요. Rust나 Visual Studio는 설치할 필요가 없습니다.

실행 전에 아래 명령의 결과를 같은 이름의 `.sha256` 파일 첫 번째 값과 비교하세요. Windows 빌드는 서명되지 않았으며 macOS 빌드는 Apple 공증과 실기 검증을 거치지 않았습니다.

```powershell
# Windows PowerShell
Get-FileHash .\LitePlay-0.2.0-win-x64.zip -Algorithm SHA256
```

```sh
# macOS 터미널
shasum -a 256 LitePlay-0.2.0-macos-arm64.zip
```

### 2. Unity 프로젝트에 패키지 설치

1. 터미널에서 `git --version`으로 Git이 실행되는지 확인합니다. Git을 방금 설치했다면 Unity Hub와 에디터를 다시 시작합니다.
2. Unity Hub에서 작업할 **Unity 6 프로젝트**를 열고 **Window → Package Manager**로 이동합니다.
3. 왼쪽 위 **+ → Install package from git URL**을 선택합니다. 아래 주소 전체를 붙여 넣고 **Install**을 누릅니다. LitePlay 오른쪽 위 **상자 → Git URL 복사** 또는 ZIP의 `INSTALL.txt`에서도 같은 주소를 찾을 수 있습니다.

```text
https://github.com/jungh0/UnityLitePlay.git?path=/unity-package#v0.2.0
```

설치 후 Package Manager의 **In Project**에서 **LitePlay**(`local.liteplay`)를 확인하세요. 컴파일이 끝나고 LitePlay의 프로젝트 탭에 **민트색 ●**가 뜨면 연결된 것입니다. 패키지는 에디터 전용입니다.

**Git 없이 설치하려면** 같은 **+** 메뉴에서 **Install package from disk**를 선택하고 압축을 푼 폴더의 `unity-package/package.json`을 엽니다. Unity가 이 폴더를 계속 참조하므로 이동하거나 삭제하지 마세요. Git으로 설치한 경우에는 별도 소스 폴더가 필요 없습니다.

## 첫 재생

1. **Unity에서 테스트할 씬을 엽니다.** LitePlay에서 해당 프로젝트 탭을 선택합니다. 같은 이름이 여러 개라면 탭에 마우스를 올려 경로를 확인하세요.
2. **오른쪽 위에서 가로 또는 세로를 고릅니다.** 화면 중앙의 ▶ 또는 하단의 민트색 ▶를 누릅니다. Unity에서 이미 재생 중이라면 중앙의 **게임 연결**을 누르세요.
3. **게임 화면을 한 번 클릭**하고 평소처럼 키보드와 마우스로 조작합니다. Mac에서는 Unity가 연 별도 Game View를 클릭하세요.
4. **하단 중앙의 ⏸**으로 일시 정지하고 ▶로 재개합니다. 테스트가 끝나면 **■ 정지**를 누릅니다.

> 탭을 바꾸거나 LitePlay를 닫으면 미리보기 연결만 해제됩니다. 이전 프로젝트는 Unity에서 계속 재생됩니다. 다시 보려면 해당 탭을 선택하고 **게임 연결**을 누르세요.

## 화면과 버튼

![상단에 프로젝트와 방향 선택, 하단에 콘솔과 재생 컨트롤이 있는 LitePlay 화면](docs/media/input-lab.png)

| 위치 | 조작 | 결과 |
| --- | --- | --- |
| 상단 왼쪽 | 프로젝트 탭 | 실행 중인 프로젝트를 전환합니다. 탭이 많으면 휠로 이동합니다. |
| 상단 오른쪽 | 눈 · Windows 전용 | Unity 메인 창을 숨기거나 복원합니다. LitePlay에서 계속 조작할 수 있습니다. |
| 상단 오른쪽 | 상자 | Git 설치 URL을 복사하거나 디스크 설치 경로를 확인합니다. |
| 상단 오른쪽 | 가로 · 세로 | 1920 × 1080 또는 1080 × 1920을 요청합니다. 프로젝트별로 선택을 기억합니다. |
| 하단 왼쪽 | 콘솔 | 선택한 프로젝트의 최근 로그 80개를 봅니다. 지우기는 LitePlay에 보관한 로그에만 적용됩니다. |
| 하단 중앙 | ■ · ▶ · ⏸ | 정지, 재생, 일시 정지와 재개를 제어합니다. |
| 하단 중앙 | 회전 화살표 | Unity에 변경된 에셋과 스크립트 확인을 요청합니다. Unity가 컴파일 중이라고 보고할 때만 회전합니다. |
| 하단 오른쪽 | 해상도 · FPS · 확대 | Unity가 보고한 수치를 확인합니다. 확대를 해제하려면 확대 버튼을 다시 누르거나 LitePlay에서 Esc를 누릅니다. |

### 탭의 점은 무엇을 뜻하나요?

| 표시 | 의미 | 다음 동작 |
| --- | --- | --- |
| 민트색 ● | 패키지 연결됨 | 컴파일이 끝나면 재생하거나 연결합니다. |
| 민트색 ○ | 패키지 등록됨, 연결 대기 | Unity 콘솔에서 컴파일 오류를 확인합니다. |
| 회색 ● | 패키지 미설치 | 해당 프로젝트에 위 Git URL로 설치합니다. |
| 점선 원 | 설치 여부 확인 불가 | Package Manager에서 직접 확인합니다. |

### Unity 창을 숨긴 채 작업하기

Windows에서는 LitePlay에서 재생할 때 기존 Game View에 일시적으로 `Play Unfocused`를 적용합니다. Unity 메인 창을 완전히 숨기려면 눈 아이콘을 누르세요. 대화상자나 별도 도구 창은 남을 수 있습니다. LitePlay를 정상 종료하면 숨긴 창이 복원됩니다. 강제 종료 후에는 앱을 다시 열고 해당 탭의 눈 아이콘을 누르세요.

## 문제 해결

| 증상 | 확인할 내용 |
| --- | --- |
| 프로젝트가 안 보입니다 | 같은 PC에서 Unity 프로젝트가 열려 있는지 확인하고 약 10초 기다립니다. `--no-discovery`로 실행했다면 직접 연결된 프로젝트만 보입니다. |
| Git 설치가 실패합니다 | Git이 PATH에 있는지, 주소에 `?path=/unity-package#v0.2.0`까지 들어갔는지 확인합니다. Git 사용이 어려우면 디스크 설치를 이용하세요. |
| 탭은 보이는데 재생이 안 됩니다 | 탭 표시를 확인하고 Unity 컴파일과 패키지 로딩이 끝날 때까지 기다립니다. Unity Console의 첫 번째 컴파일 오류부터 해결하세요. |
| 재생 중인데 화면이 비어 있습니다 | 설치 안내 창을 닫고 **게임 연결**을 누릅니다. Windows에서 입력만 된다면 Direct3D 11과 패키지 버전을 확인합니다. Mac은 별도 창을 사용합니다. |
| 키보드 입력이 안 됩니다 | 게임 화면을 클릭해 포커스를 주고 일시 정지 상태인지 확인합니다. |

[추가 진단 방법](docs/06-development-and-deployment.md) · [알려진 제한](docs/07-security-and-known-issues.md)

## 업데이트와 제거

### 앱에서 새 버전 확인

> **0.1.0 사용자**는 0.2.0 데스크톱 ZIP을 한 번 직접 받아 실행하세요. 재생을 멈추고 기존 공식 Git 주소로 설치한 프로젝트 탭에서 **↓ 패키지**를 누르세요. `Packages/manifest.json`의 주소가 `#v0.2.0`으로 바뀌면 **작업을 저장하고 Unity 프로젝트를 다시 열어** 첫 업데이트를 마치세요. Package Manager에서 LitePlay 0.2.0이 표시되는지 확인합니다. 위 Git URL을 직접 설치해도 됩니다.

앱을 열 때와 이후 6시간마다 GitHub 릴리스를 확인합니다. **상자 → 새 버전 자동 확인**에서 끄거나 **지금 확인**으로 직접 조회할 수 있습니다. 확인만으로 앱이나 프로젝트 파일을 바꾸지 않습니다.

| 상단 표시 | 한 번 클릭하면 |
| --- | --- |
| ↓ 앱 | 실행 중인 플랫폼의 ZIP을 다운로드하고 SHA-256을 확인한 뒤 앱을 교체하고 재시작합니다. 앱 폴더에 쓰기 권한이 필요합니다. |
| 탭의 ↑와 ↓ 패키지 | 해당 탭을 선택하고 **↓ 패키지**를 누르면 그 프로젝트의 공식 Git 패키지만 갱신합니다. 재생·일시 정지 중이면 정지를 누르세요. 컴파일이 끝나면 작업이 시작됩니다. |
| 대기 취소 | Unity에 설치 요청을 보내기 전까지 예약을 취소합니다. |

두 업데이트가 모두 보이면 앱을 먼저 교체한 다음 프로젝트별로 패키지를 갱신하세요. 패키지 작업 중에는 앱 교체가 잠깁니다. 팀 프로젝트의 Git 변경 목록에서 `Packages/manifest.json`과 `Packages/packages-lock.json`을 확인하세요. 디스크 설치, 내장 패키지와 다른 저장소의 패키지는 직접 관리합니다. 앱을 교체해도 ZIP에 동봉된 로컬 패키지는 그대로입니다.

### 수동 업데이트

주소 끝의 `#v0.2.0`이 설치 버전을 고정합니다. 하단 회전 화살표는 Unity 프로젝트 변경을 반영하는 버튼입니다.

1. [Releases](https://github.com/jungh0/UnityLitePlay/releases)에서 새 버전의 ZIP을 받아 별도 폴더에 풉니다. 기존 LitePlay를 종료하고 새 앱을 실행합니다.
2. 각 프로젝트에서 재생을 멈추고 **Install package from git URL**에 새 릴리스의 주소를 입력합니다. 같은 패키지 ID를 Git으로 업데이트할 때는 기존 패키지를 먼저 삭제할 필요가 없습니다.
3. 디스크 설치를 사용했다면 새 폴더의 `unity-package/package.json`을 선택합니다. 디스크에서 Git으로 옮기거나 이전 이름의 패키지를 사용 중이면 기존 패키지를 먼저 제거하세요.
4. 다시 컴파일된 뒤 연결을 확인합니다. 팀 프로젝트라면 `Packages/manifest.json`과 `Packages/packages-lock.json`을 함께 커밋하세요.

제거하려면 각 프로젝트의 Package Manager에서 **LitePlay → Remove**를 선택합니다. 디스크 설치 폴더를 참조하는 프로젝트가 더 없는지 확인한 뒤 앱을 종료하고 압축을 푼 폴더를 삭제하세요.

## 샘플로 바로 디버깅

샘플은 [소스 ZIP](https://github.com/jungh0/UnityLitePlay/archive/refs/tags/v0.2.0.zip)에 포함됩니다. 소스 전체를 풀고 Unity Hub에서 `sample/` 폴더를 추가해 Unity 6000.0.68f1로 엽니다. 옆에 있는 `unity-package/`를 자동으로 참조하므로 패키지는 따로 설치할 필요가 없습니다.

배포 앱에서 **sample → 재생**을 누르세요. 빈 씬에서도 [Input Lab](sample/Assets/InputLab.cs)이 시작됩니다. 화면을 클릭하면 궤도 중심이 이동하고 스페이스바를 누르면 회전 방향과 색이 바뀝니다. 화면의 CLICK과 SPACE 숫자가 올라가면 입력이 정상입니다.

직접 빌드하려면 Windows에서 소스 루트의 세 파일을 사용하세요. 처음 빌드할 때는 [빌드 도구](docs/06-development-and-deployment.md)가 필요합니다.

| 파일 | 동작 |
| --- | --- |
| [Debug.cmd](Debug.cmd) | LitePlay 디버그 빌드를 실행합니다. 이미 실행 중이면 기존 창을 엽니다. |
| [Build.cmd](Build.cmd) | 릴리스 빌드와 배포용 ZIP, SHA-256 체크섬을 artifacts 아래에 만듭니다. |
| [StartSampleUnity.cmd](StartSampleUnity.cmd) | Unity 6000.0.68f1에서 [sample](sample/Packages/manifest.json) 프로젝트만 엽니다. |

소스에서 바로 실행하려면 Windows에서는 `Debug.cmd`와 `StartSampleUnity.cmd`를 각각 실행하세요. macOS에서는 PowerShell 7로 `pwsh -File scripts/debug.ps1`과 `pwsh -File scripts/sample.ps1`을 실행합니다.

## PowerShell로 제어하기

녹화할 때는 `LitePlay.exe --no-discovery`로 실행해 프로세스와 Unity CLI 검색을 끌 수 있습니다. 패키지가 직접 연결한 프로젝트는 계속 표시됩니다. 공유 전에 탭, 툴팁과 콘솔 내용을 확인하세요.

앱을 열어 둔 채 ZIP을 푼 폴더에서 PowerShell을 실행합니다. macOS에서는 PowerShell 7을 사용하세요. `MyGame`을 `list`에 표시된 프로젝트 폴더명으로 바꾸세요. 이름이 겹치면 따옴표로 감싼 절대 경로를 사용합니다. 아래 명령은 한 줄씩 필요할 때 실행하세요.

Windows에서 `hide`와 `show`는 상단 눈 아이콘과 같은 동작을 합니다. `list`의 `hidden` 값으로 LitePlay가 숨긴 창을 확인할 수 있습니다.

```powershell
.\LitePlay.ps1 list
.\LitePlay.ps1 hide MyGame
.\LitePlay.ps1 show MyGame
.\LitePlay.ps1 refresh MyGame
.\LitePlay.ps1 play MyGame
.\LitePlay.ps1 pause MyGame
.\LitePlay.ps1 step MyGame
.\LitePlay.ps1 resume MyGame
.\LitePlay.ps1 logs MyGame
.\LitePlay.ps1 stop MyGame
```

현재 선택된 프로젝트에 CLI로 `play`, `restart`, `stop`을 보내면 먼저 검수 창을 분리합니다. 한 프레임 진행은 일시 정지 중에 `step`으로 합니다. 화면을 연결한 뒤 `.\LitePlay.ps1 shot MyGame`을 실행하면 사진 폴더에 PNG가 저장됩니다. Unity 제어 명령의 `sent`는 전송 큐에 등록됐다는 뜻입니다. 재생 결과는 `list`로, 캡처 결과는 `logs`와 실제 PNG 파일로 확인하세요.

이미 연 샘플을 자동으로 선택하려면 소스 루트에서 아래 명령을 실행하세요. 준비된 샘플은 재생하고, 재생 중이거나 일시 정지된 샘플에는 화면만 연결합니다.

```powershell
.\LitePlay.ps1 sample (Resolve-Path .\sample).Path
```

창 복원, 일시 정지, 한 프레임 진행 등은 [전체 명령과 응답](docs/04-protocol.md)을 참고하세요.

## 빌드

```sh
cargo build --locked --release --manifest-path desktop/Cargo.toml
```

[네이티브 빌드와 실행 요건](docs/06-development-and-deployment.md)을 참고하세요. UI와 Windows 표시 코드는 앱에 포함됩니다.

## 기여와 라이선스

[기여 및 릴리스 절차](CONTRIBUTING.md)를 참고하세요. 프로젝트 코드는 [Apache License 2.0](LICENSE)을 따릅니다. Lucide와 Feather에서 유래한 아이콘의 [라이선스 고지](docs/Lucide-LICENSE.txt)를 함께 제공합니다. 릴리스 ZIP의 docs 폴더에는 Rust 의존성 고지도 포함됩니다.

## 문서

[문서 안내](docs/README.md)에서 [화면과 연결 구조](docs/02-architecture.md), [명령과 상태](docs/04-protocol.md) 순으로 읽으세요. [문제 해결](docs/06-development-and-deployment.md)과 [알려진 제한](docs/07-security-and-known-issues.md)도 바로 볼 수 있습니다.

코드와 영향을 받는 문서는 같은 커밋 또는 같은 PR에서 수정합니다. 파일 구성이나 역할이 바뀌면 [파일 색인](docs/08-file-index.md)을, 문서 범위나 주요 내용이 바뀌면 [변경 이력](docs/CHANGELOG.md)을 갱신합니다. 자세한 기준은 [문서 관리 정책](docs/09-documentation-maintenance.md)을 따릅니다.

LitePlay는 독립 프로젝트이며 Unity Technologies 및 그 계열사와 제휴 관계가 없고 후원이나 공식 인증을 받지 않았습니다. Unity는 미국 및 기타 국가에서 Unity Technologies 또는 그 계열사의 상표 또는 등록 상표입니다.
