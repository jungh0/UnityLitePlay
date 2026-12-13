# LitePlay

[English](README.md) · [실행 화면](docs/media/input-lab.png) · [보안 신고](SECURITY.md)

**0.1.0 프리뷰** · Windows x64 · macOS 실험 버전

Unity 6 에디터의 Game View를 직접 조작하는 Rust + Tauri 2 검수 앱입니다. 여러 프로젝트의 재생 상태와 콘솔을 한곳에서 확인합니다. 영상 스트리밍이나 브라우저 서버를 사용하지 않습니다.

![Windows에서 직접 클릭과 스페이스 입력을 받는 샘플](docs/media/demo.gif)

| 환경 | 게임 화면과 입력 |
| --- | --- |
| Windows x64 · WebView2 | 실제 Game View를 앱에 삽입합니다. Direct3D 11에서는 GPU 텍스처도 공유합니다. |
| macOS · 실험 단계 | Unity가 별도 Game View 창을 엽니다. 그 창에서 직접 조작합니다. 실제 Mac에서의 실행 검증은 남아 있습니다. |

이전 버전에서 전환할 때는 기존 패키지를 제거하고 새 경로의 `unity-package/package.json` 또는 새 릴리스의 Git URL로 다시 설치하세요. 패키지 ID와 통신 경로가 바뀌어 앱과 패키지를 함께 업데이트해야 합니다.

## 사용 목적에 맞는 시작 방법

- **배포 ZIP을 받았다면** [설치 절차](#github에서-설치)를 따르세요. Windows에서는 압축을 푼 폴더의 `Start.cmd`로 앱을 엽니다.
- **소스를 내려받았다면** 아래 세 실행 파일을 사용하세요. 샘플과 개발용 스크립트는 소스에만 포함됩니다.

## 샘플로 바로 디버깅

Windows에서는 프로젝트 루트의 세 파일을 용도에 맞게 실행합니다. 처음 빌드할 때는 [빌드 도구](docs/06-development-and-deployment.md)가 필요합니다.

| 파일 | 동작 |
| --- | --- |
| [Debug.cmd](Debug.cmd) | LitePlay 디버그 빌드를 실행합니다. 이미 실행 중이면 기존 창을 엽니다. |
| [Build.cmd](Build.cmd) | 릴리스 빌드와 배포용 ZIP, SHA-256 체크섬을 artifacts 아래에 만듭니다. |
| [StartSampleUnity.cmd](StartSampleUnity.cmd) | Unity 6000.0.68f1에서 [sample](sample/Packages/manifest.json) 프로젝트만 엽니다. |

샘플을 검수하려면 Debug.cmd와 StartSampleUnity.cmd를 실행한 뒤 LitePlay의 sample 탭에서 재생을 누르세요. macOS에서는 PowerShell 7로 각각 `pwsh -File scripts/debug.ps1`, `pwsh -File scripts/sample.ps1`을 실행합니다.

- **클릭**으로 궤도 중심을 옮기고 **스페이스**로 회전 방향과 색을 바꿉니다. 콘솔에서 CLICK과 SPACE를 확인하고 가로·세로 전환, 일시 정지와 재개를 시험하세요.
- 수동 실행은 Unity Hub에서 `sample/`을 프로젝트로 추가하고 앱에서 재생을 누릅니다. 빈 씬에서 시작해도 됩니다. [샘플 코드](sample/Assets/InputLab.cs)와 [진단 방법](docs/06-development-and-deployment.md)을 참고하세요.

## GitHub에서 설치

1. 프리뷰가 게시되면 이 저장소의 **Releases**에서 같은 버전의 `LitePlay-버전-플랫폼.zip`과 `.sha256` 파일을 받습니다. PowerShell의 `Get-FileHash .\LitePlay-0.1.0-win-x64.zip` 결과를 해당 체크섬과 비교하세요. ZIP 전체를 풀고 Windows에서는 `Start.cmd`, macOS에서는 `app/LitePlay.app`을 실행합니다. macOS 실험 빌드는 Apple 공증을 받지 않았습니다.
2. Git을 설치하고 `git --version`이 동작하는지 확인합니다. 새로 설치했다면 Unity Hub와 에디터를 다시 시작합니다.
3. 앱 오른쪽 위의 **상자 아이콘 → Git URL 복사**를 누릅니다. 같은 주소가 릴리스 설명과 ZIP의 `INSTALL.txt`에도 있습니다.
4. Unity에서 **Window → Package Manager → + → Install package from git URL**을 선택하고 주소를 붙여 넣어 설치합니다. 패키지 없이도 탭은 보일 수 있습니다. 컴파일이 끝나면 탭에 민트색 **●**가 표시되는지 확인하세요.

[Unity Git 의존성 문법](https://docs.unity3d.com/6000.0/Documentation/Manual/upm-git.html)에 따른 주소 형식입니다. 직접 입력할 때는 소유자, 저장소명과 태그를 실제 값으로 바꾸세요.

```text
https://github.com/OWNER/REPOSITORY.git?path=/unity-package#v0.1.0
```

Git으로 설치하면 개발용 소스 폴더를 삭제해도 됩니다. 검수할 때는 압축을 푼 데스크톱 앱을 별도로 실행하세요. 다른 PC에서 의존성을 다시 받으려면 Git과 저장소 접근 권한이 필요합니다. 팀 프로젝트에는 `Packages/manifest.json`과 `Packages/packages-lock.json`을 함께 관리하세요.

### 다른 설치 방법과 업데이트

- **디스크 설치** — Git 없이도 Package Manager의 **+ → Install package from disk**에서 압축을 푼 `unity-package\package.json`을 선택할 수 있습니다. 이 경우 설치 폴더를 유지하세요.
- **디스크에서 Git으로 전환** — 기존 로컬 패키지를 Package Manager에서 제거한 뒤 위 Git URL로 설치하세요. 패키지 ID는 `local.liteplay`로 같습니다. 프로젝트의 Packages 폴더에 직접 복사한 패키지가 있다면 변경 내용을 백업하고 중복을 해소하세요.
- **버전 변경** — 새 릴리스의 앱과 새 태그의 URL을 함께 사용하세요. 태그를 고정하면 새 버전이 자동으로 적용되지 않습니다. 제거할 때는 Package Manager에서 LitePlay를 선택하고 Remove를 누릅니다.
- **소스에서 실행** — Windows는 소스 루트의 `Debug.cmd`, macOS는 `cargo run --locked --manifest-path desktop/Cargo.toml`을 사용합니다. 일반 소스 빌드는 디스크 설치 안내를 표시합니다.

## 첫 재생

선택한 프로젝트가 컴파일 중이면 하단의 변경 반영 아이콘이 민트색으로 회전합니다. Unity가 컴파일 종료를 보고하면 멈춥니다.

상단 탭에는 실행 중인 Unity 프로젝트만 표시됩니다. 민트색 **●**는 연결됨, **○**는 설치 후 연결 대기, 회색 **●**는 미설치, 점선 원은 확인이 필요한 상태입니다. 탭에 마우스를 올리면 경로와 상태가 보입니다. 프로젝트가 많으면 탭 위에서 휠로 이동하세요. 프로젝트 목록은 약 10초마다 자동으로 갱신됩니다.

1. 탭을 선택하고 오른쪽 위에서 가로 또는 세로 방향을 고릅니다. 화면 중앙이나 하단의 재생 버튼을 누르면 LitePlay가 전용 Game View를 만듭니다. 하단 중앙 버튼으로 일시 정지와 재개를 할 수 있습니다. 이미 재생 중이라면 탭이나 화면 중앙의 연결 아이콘을 누르세요. 게임 영역을 클릭하면 직접 조작할 수 있습니다.
2. 프로젝트 전환과 LitePlay 종료 시 검수용 창만 닫습니다. 게임까지 멈추려면 정지 버튼을 사용합니다. CLI의 `shot` 명령으로 현재 Game View 프레임을 사진 폴더에 PNG로 저장할 수 있습니다.

표시되는 FPS는 Unity 측 수치입니다. 앱과 패키지를 함께 업데이트하세요. Windows x64 전용 LitePlayFeed.dll을 교체할 때는 해당 패키지를 사용하는 에디터를 닫아야 합니다.

## Unity 창 숨기기

Windows에서 프로젝트 탭을 선택하고 오른쪽 위 상자 옆의 **눈 아이콘**을 누릅니다. 해당 Unity 에디터 메인 창이 숨겨지며 한 번 더 누르면 다시 보입니다. LitePlay 탭과 게임 미리보기는 유지됩니다. 별도로 띄운 도구 창과 대화상자는 남을 수 있습니다.

LitePlay를 정상 종료하면 숨긴 창을 다시 표시합니다. 강제 종료 후에는 LitePlay를 다시 열고 눈 아이콘을 누르세요. 이전 버전의 탭 숨김 설정은 적용하지 않습니다.

## 포커스

자동 검색과 CLI의 `play`는 검수 창을 새로 붙이지 않습니다. 게임을 LitePlay 안에서 보려면 재생 중인 프로젝트 탭을 누르세요. Windows에서 LitePlay로 재생하거나 재시작하면 기존 Game View에 잠시 `Play Unfocused`를 적용해 최소화된 Unity 창을 유지합니다. 전환 후에는 각 창의 원래 설정을 복원합니다. 검수 화면을 클릭하면 게임이 입력을 받습니다. Unity에서 직접 누르는 재생 버튼, 확인 대화상자와 macOS 별도 창은 이 처리의 대상이 아닙니다.

## AI 및 터미널

녹화할 때는 `LitePlay.exe --no-discovery`로 실행해 프로세스와 Unity CLI 검색을 끌 수 있습니다. 패키지가 직접 연결한 프로젝트는 계속 표시됩니다. 공유 전에 탭, 툴팁과 콘솔 내용을 확인하세요.

앱이 열려 있을 때 PowerShell에서 실행합니다. 이름이 겹치는 경우 절대 경로를 사용합니다.

Windows에서 `hide`와 `show`는 상단 눈 아이콘과 같은 동작을 합니다. `list`의 `hidden` 값으로 LitePlay가 숨긴 창을 확인할 수 있습니다.

```powershell
.\LitePlay.ps1 list
.\LitePlay.ps1 hide MyGame
.\LitePlay.ps1 show MyGame
.\LitePlay.ps1 refresh MyGame
.\LitePlay.ps1 play MyGame
.\LitePlay.ps1 logs MyGame
.\LitePlay.ps1 stop MyGame
```

현재 선택된 프로젝트에 CLI로 `play`, `restart`, `stop`을 보내면 먼저 검수 창을 분리합니다. `shot`은 검수 창이 연결된 상태에서 사용하세요. Unity 제어 명령의 `sent`는 전송 큐에 등록됐다는 뜻입니다. 재생 결과는 `list`로, 캡처 결과는 `logs`와 실제 PNG 파일로 확인하세요.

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
