# 개발과 문제 해결

## 실행과 빌드

- Unity 6 에디터와 [Editor 전용 UPM 패키지](../unity-package/package.json)가 필요하다. Windows x64는 WebView2 Runtime을 사용한다. macOS 실험 버전은 시스템 WebView를 사용한다.
- 소스 빌드는 Rust stable과 Cargo가 필요하다. Windows는 x64 MSVC 툴체인, Visual Studio C++ 데스크톱 도구 및 Windows SDK를, macOS는 Xcode Command Line Tools를 준비한다. UI는 별도 npm 빌드가 없다.
- 루트에서 `cargo run --locked --manifest-path desktop/Cargo.toml`로 실행한다. 데스크톱 UI와 Rust를 수정한 뒤 다시 빌드한다. Windows 표시 코드는 [build.rs](../desktop/build.rs)가 C++17로 정적 링크한다.
- Unity용 [Feed.cpp](../native/Feed.cpp)를 변경하면 패키지를 쓰는 에디터를 닫고 x64 Visual Studio Developer Command Prompt에서 `native\build.cmd`를 실행한다. [LitePlayFeed.dll](../unity-package/Runtime/LitePlayFeed.dll.meta)을 소스와 함께 갱신한다. Git으로 설치하는 사용자는 직접 컴파일하지 않는다.
- [빌드 검증과 GitHub 릴리스 절차](../CONTRIBUTING.md)에서 버전 규칙과 ZIP 구성을 확인한다.

[Cargo.toml](../desktop/Cargo.toml)은 Rust 2021 에디션과 의존성 범위를 지정한다. [Cargo.lock](../desktop/Cargo.lock)에 고정된 주요 버전은 Tauri 2.13.1, Tokio 1.54.2, sysinfo 0.37.2다.

Windows의 [Build.cmd](../Build.cmd)는 기본 Windows PowerShell 5.1로 패키징을 실행한다. 배포용 Start.cmd는 ZIP에만 생성된다. [Debug.cmd](../Debug.cmd)는 [디버그 스크립트](../scripts/debug.ps1)를 실행한다.

1. 이름이 LitePlay인 프로세스가 있으면 실행 위치와 관계없이 `activate`를 요청하고 빌드를 생략한다. 다른 소스 폴더로 전환하거나 변경한 코드를 빌드하려면 기존 앱을 종료한다.
2. 실행 중인 앱이 없으면 PATH에서 Cargo를 찾고 Windows에서는 홈의 `.cargo/bin/cargo.exe`도 확인한다. Cargo가 없을 때만 `desktop/target/debug`의 기존 실행 파일을 사용한다. 빌드 오류가 나면 중단한다.
3. 새 앱이 1.5초 안에 종료되면 오류로 처리한다. 시작 로그와 [연결 상태](04-protocol.md)를 확인한다.

## 패키징과 자동 검사

[패키징 스크립트](../scripts/package.ps1)는 Rust 호스트가 Windows x64 MSVC 또는 macOS arm64·x64일 때 실행된다. 패키지 이름과 점으로 구분한 세 숫자로 된 버전(`0.2.0` 등), Cargo 버전, Apache 라이선스 파일 일치 여부를 확인한다. 포함된 DLL은 x64 형식과 세 심벌 문자열을 검사한다. DLL은 별도로 빌드해야 한다. macOS에서는 PowerShell 7로 실행한다. 패키징 시 Cargo의 대소문자만 다른 기능 이름을 구분해 읽는다.

- `-Repository OWNER/REPO`를 주면 패키지 버전 앞에 v를 붙여 Git 설치 주소를 만든다. `-Tag`를 명시하면 저장소가 필요하고 태그도 이 값과 일치해야 한다. 저장소를 생략하면 Cargo의 `repository`를 사용한다. 앱과 ZIP의 `INSTALL.txt`에 같은 주소가 들어간다. 태그가 공개되어야 해당 주소로 설치할 수 있다.
- 디버그와 패키징 스크립트는 `CARGO_TARGET_DIR`을 `desktop/target`으로 정한다. 패키징은 `CARGO_ENCODED_RUSTFLAGS`에 홈, 소스 루트와 별도 지정한 `CARGO_HOME`의 경로 치환 옵션을 설정한다.
- [GitHub Actions](../.github/workflows/release.yml)는 PR, main 푸시와 `v*` 태그에서 Rust 테스트, Node 기반 UI 테스트와 패키징을 수행한다. Unity 컴파일과 실기 검사는 별도다. 서식과 Clippy도 CI에서 검사한다. 게시 조건은 [기여 안내](../CONTRIBUTING.md)를 따른다.

Windows CI에서 [플러그인 검증](../native/verify.ps1)은 [체크섬](../native/feed.sha256)과 일치하는 소스와 DLL을 확인하고 별도 폴더에서 빌드한다. 양쪽의 x64 헤더와 내보낸 세 함수를 대조한다. MSVC 버전이 다르면 바이너리가 달라질 수 있어 CI에서는 해시 차이를 경고한다. 같은 도구로 빌드한 로컬 검증에서는 `-RequireIdentical`을 사용한다.

배포용 파일은 스크립트의 명시적 목록에서 복사한다. 패키지 파일을 추가하면 이 목록도 갱신한다. [공개 검사](../scripts/check-public.py)는 Python 3에서 실행하며 지정한 ZIP의 SHA-256과 내부 파일, 릴리스 설명, Git 공개 후보의 민감 정보 패턴을 확인한다. 이미지 속 글자나 Git 작성자 정보는 별도로 검토한다. 릴리스 설명에 실제 저장소의 Actions 상태 배지가 자동 생성된다.

## 샘플 디버깅

[실행 스크립트](../scripts/sample.ps1)는 [ProjectVersion.txt](../sample/ProjectSettings/ProjectVersion.txt)에서 에디터 버전을 읽어 Unity Hub 기본 설치 위치를 찾는다. 사용자 지정 경로는 `UNITY_EDITOR_PATH` 또는 `pwsh -File scripts/sample.ps1 -Editor "경로"`로 지정한다. 실행 파일까지 포함한다. Windows에서는 D3D11을 요청한다.

[manifest.json](../sample/Packages/manifest.json)의 상대 경로는 Packages 폴더에서 저장소의 unity-package를 가리킨다. 별도 설치가 필요 없다. 처음 열 때 기본 설정과 Library를 Unity가 생성한다. [InputLab.cs](../sample/Assets/InputLab.cs)는 씬 로드 후 메인 카메라가 없으면 생성한다. 백그라운드 실행을 켜고 수직 동기화를 끈 뒤 목표를 60 FPS로 설정한다. Game View를 왼쪽 클릭하고 스페이스바를 눌러 CLICK과 SPACE 카운터가 각각 증가하는지 확인한다. 빈 씬 상태에서 [검수 절차](../README.ko.md#샘플로-바로-디버깅)를 진행한다. 주 프로젝트를 수정할 필요가 없다.

Windows 포커스 회귀 검사에서는 샘플의 Game View 설정을 확인한 뒤 Unity 메인 창을 최소화한다. LitePlay에서 재생하고 정지가 끝나면 다시 재생한다. 두 경우 모두 Unity가 최소화된 채로 검수 화면이 연결되는지, 다른 앱으로 이동해도 Unity가 전면에 나타나지 않는지 확인한다. 정지 후 원래 Game View 재생 설정도 확인한다.

| 증상 | 확인 순서 |
| --- | --- |
| 프로젝트가 없다 | `--no-discovery` 사용 여부와 패키지 컴파일, LitePlay 실행을 확인한다. 시작 시와 이후 약 10초마다 [검색 모듈](../desktop/src/discovery.rs)이 Unity 프로세스의 -projectPath와 같은 PID의 CLI 경로를 합친다. 선택적인 PATH의 unity.exe 또는 unity에 `status --json`을 요청하며 최대 4초 기다린다. 경로를 읽지 못해도 패키지가 직접 연결되면 표시된다. |
| 설치됨 또는 연결 중 | 미연결 프로젝트는 Packages 아래 manifest.json, packages-lock.json과 local.liteplay/package.json에서 패키지 등록을 확인한다. 등록 정보가 실제 로드 성공을 보장하지는 않는다. 확인할 수 없으면 확인 필요로 표시한다. 연결이 늦어지면 재컴파일 여부와 [상태 보고](04-protocol.md)를 확인한다. |
| Windows에서 입력만 된다 | 안내 창을 닫고 게임 연결, CLI의 attached와 크기, D3D11 설정, DLL 버전과 GPU 오류를 차례로 확인한다. |
| macOS에서 앱 안에 게임이 없다 | Unity의 별도 Game View를 확인한다. 앱 내부 삽입은 지원하지 않는다. |
| 샘플 시작 실패 | StartSampleUnity.cmd는 Unity만 연다. 이미 열린 샘플은 중복 실행하지 않는다. 콘솔 오류와 Unity 경로를 확인한다. Windows에서는 Temp/UnityLockfile을 독점 읽기할 수 있으면 다시 연다. macOS는 파일이 남아 있으면 실행 중으로 판단하므로 실제 에디터 프로세스도 확인한다. |

기본 로그는 [저장 위치](04-protocol.md#저장-위치)에 있다. `LITEPLAY_TRACE=1`은 Windows의 스테이지 좌표와 GPU 제출 수를 추가 기록한다. 디버그 스크립트가 앱을 새로 시작할 때 켠다. 장시간 사용 시 로그 크기를 확인한다.

## 업데이트 검증

릴리스 ZIP의 이름과 내부 경로는 [업데이트 코드](../desktop/src/updates.rs)의 입력이다. GitHub API가 돌려주는 자산의 SHA-256, 크기 및 공식 URL을 확인한다. `cargo test`는 버전 선택, 손상 파일 거부, 교체 실패 복구, 패키지 대기 및 취소를 오프라인으로 검사한다. Windows에서는 실행 중인 테스트 파일 교체와 새 프로세스 실행도 검사한다.

네트워크 검증이 허용된 경우 `cargo test --locked --manifest-path desktop/Cargo.toml public_release_download_and_digest -- --ignored`로 공개 ZIP을 임시 폴더에 풀어 본다. 이 테스트는 앱을 설치하거나 실행하지 않는다. 실제 버전 간 검증에는 서로 다른 두 릴리스가 필요하다. 별도 프로젝트에서 패키지 변경 전후의 Git 태그와 잠금 파일, Unity 재연결과 앱 재시작을 확인한다.
