# 파일 색인

경로는 저장소 루트 기준이다. 제품 코드, 설정, 문서와 개발용 샘플을 포함한다. DLL과 아이콘은 바이너리이며 빌드·로딩 참조를 확인한다. Cargo.lock과 packages-lock.json은 의존성 해석 결과다. 파일 추가·이동·삭제와 역할 변경을 같은 변경에서 반영한다.

2026-12-13 기준 공개 후보 74개는 텍스트 69개와 바이너리 5개다. 바이너리는 ICO, PNG 두 장, 샘플 GIF와 Windows DLL이다. DLL은 동일한 로컬 MSVC 환경에서 다시 빌드한 결과와 바이트 단위로 일치했다.

## 시작과 문서

| 파일 | 역할 |
| --- | --- |
| `.gitattributes` | 네이티브 DLL 바이너리 처리와 스크립트 줄바꿈 규칙 |
| `.github/workflows/release.yml` | Windows와 macOS 빌드 검사 및 버전 태그 기반 GitHub Release 발행 |
| `.github/ISSUE_TEMPLATE/bug.yml` | 재현 절차와 환경을 받는 오류 신고 양식 |
| `.github/ISSUE_TEMPLATE/feature.yml` | 개선 제안 양식 |
| `.github/pull_request_template.md` | 기여 시 테스트·문서·개인정보 검토 목록 |
| `scripts/check-public.py` | Git 공개 후보와 지정 ZIP의 경로·자격 증명 패턴 및 체크섬 검사 |
| `scripts/package.ps1` | 플랫폼별 빌드, 버전·URL 검증과 ZIP 및 SHA-256 생성 |
| `scripts/install-ui.test.cjs` | 설치 복사, 탭·창 숨김, 업데이트 알림과 취소, 컴파일 표시, 재생과 샘플 요청의 모의 검사 |
| `LICENSE` | Apache License 2.0 원문 |
| `CONTRIBUTING.md` | 기여, 테스트와 릴리스 기준 |
| `.gitignore` | 앱 게시물, 실험 폴더, 빌드 결과와 로컬 비밀 파일 제외 |
| `Debug.cmd` | Windows 디버그 앱 실행 |
| `Build.cmd` | Windows 릴리스 빌드와 ZIP 생성 |
| `StartSampleUnity.cmd` | Windows 샘플 Unity 에디터 실행 |
| `scripts/debug.ps1` | 앱 개발 빌드와 기존 창 재사용 |
| `scripts/sample.ps1` | Unity 경로 확인과 샘플 프로젝트 단독 실행 |
| `LitePlay.ps1` | 명령 인수와 파이프·소켓 클라이언트 |
| `README.md` | 영문 시작 안내와 샘플 시연 |
| `README.ko.md` | 한국어 설치, 실행과 CLI 사용 안내 |
| `SECURITY.md` | 취약점 비공개 신고와 사용자 데이터 보호 |
| `docs/media/demo.gif` | Windows 입력 샘플 시연 |
| `docs/media/input-lab.png` | 실행 화면 캡처 |
| `AGENTS.md` | 문서 동기화 계약 |
| `docs/README.md` | 검토 기준과 작업별 탐색 |
| `docs/02-architecture.md` | 창 수명과 렌더링 흐름 |
| `docs/04-protocol.md` | IPC, 상태 전이와 저장 형식 |
| `docs/06-development-and-deployment.md` | 빌드, 배포와 문제 해결 |
| `docs/07-security-and-known-issues.md` | 신뢰 경계와 오류 근거 |
| `docs/08-file-index.md` | 파일 역할과 검토 범위 |
| `docs/09-documentation-maintenance.md` | 변경별 갱신과 검증 |
| `docs/CHANGELOG.md` | 문서 변경 이력 |
| `docs/Lucide-LICENSE.txt` | Lucide와 Feather 유래 아이콘의 라이선스 고지 |

## 데스크톱

| 파일 | 역할 |
| --- | --- |
| `desktop/Cargo.toml` | Rust 패키지와 실행 대상, 의존성 및 Cargo 기능 |
| `desktop/Cargo.lock` | Cargo 의존성 버전 고정 |
| `desktop/build.rs` | UI 변경 감지와 Windows C++ 정적 링크 |
| `desktop/tauri.conf.json` | 앱 창, UI 번들, 보안 정책 |
| `desktop/icon.ico` | Windows 앱 아이콘 |
| `desktop/icon.png` | Tauri 번들 설정에서 참조하는 PNG 아이콘 |
| `desktop/src/main.rs` | 진입점, 검색, UI 명령, 종료 처리 |
| `desktop/src/discovery.rs` | 실행 중인 Unity PID와 경로 수집, 패키지 등록 확인과 검사 |
| `desktop/src/lite_play.rs` | 프로젝트 상태와 패키지 업데이트 대기, Unity 메인 창 제어, CLI와 단위 테스트 |
| `desktop/src/ipc.rs` | Windows 파이프, macOS 소켓과 세션 관리 |
| `desktop/src/updates.rs` | GitHub 릴리스 조회, 버전과 해시 검사, 앱 교체와 복구, 0.1.0 Git 의존성 이전 및 테스트 |
| `desktop/src/stage.rs` | 호스트 배치와 GPU 뷰 수명 |
| `desktop/UI/index.html` | 검수 화면, 아이콘과 연결 대화상자 |
| `desktop/UI/app.js` | 프로젝트 선택, 버튼 상태, 좌표와 메시지 |
| `desktop/UI/style.css` | 반응형 레이아웃, 스테이지 비율과 상태 표시 |

## 네이티브와 Unity

| 파일 | 역할 |
| --- | --- |
| `native/build.cmd` | Windows Unity 플러그인 컴파일과 링크 |
| `native/feed.sha256` | 배포하는 플러그인 소스와 DLL의 기준 해시 |
| `native/verify.ps1` | 별도 디렉터리에서 재빌드 후 DLL 해시·아키텍처·내보낸 함수 검사 |
| `native/Feed.cpp` | Unity 렌더 콜백과 공유 텍스처 생성 |
| `native/Display.cpp` | GPU 프레임 소비, 스왑 체인과 합성, Windows 에디터 창 숨김과 복구 |
| `unity-package/README.md` | UPM 설치와 패키지 동작 안내 |
| `unity-package/README.md.meta` | 패키지 설명 문서 식별자 |
| `unity-package/LICENSE.md` | Git 하위 폴더 설치 시 동봉되는 라이선스 |
| `unity-package/LICENSE.md.meta` | 패키지 라이선스 식별자 |
| `unity-package/package.json` | UPM 식별자와 Unity 기준 버전 |
| `unity-package/package.json.meta` | 패키지 매니페스트 임포터 |
| `unity-package/Runtime.meta` | Runtime 폴더 식별자 |
| `unity-package/Runtime/LitePlay.asmdef` | Editor 전용 어셈블리 정의 |
| `unity-package/Runtime/LitePlay.asmdef.meta` | 어셈블리 임포터 정보 |
| `unity-package/Runtime/Bridge.cs` | 연결, 명령 실행, UPM 업데이트와 설치 버전 보고 |
| `unity-package/Runtime/Bridge.cs.meta` | 브리지 스크립트 식별자 |
| `unity-package/Runtime/PlayFocus.cs` | Windows에서 LitePlay 재생 전환 시 Game View 포커스 설정 보관과 복원 |
| `unity-package/Runtime/PlayFocus.cs.meta` | 포커스 처리 스크립트 식별자 |
| `unity-package/Runtime/NativePreview.cs` | 창 삽입, 프레임 공유와 PNG 저장 |
| `unity-package/Runtime/NativePreview.cs.meta` | 창 제어 스크립트 식별자 |
| `unity-package/Runtime/LitePlayFeed.dll` | Unity가 로드하는 공유 모듈 |
| `unity-package/Runtime/LitePlayFeed.dll.meta` | Windows x86_64 에디터용 플러그인 제한 |

## 개발용 샘플

| 파일 | 역할 |
| --- | --- |
| `sample/Assets/InputLab.cs` | 빈 씬에서 입력·회전·프레임 표시 자동 생성 |
| `sample/Assets/InputLab.cs.meta` | 샘플 스크립트 GUID |
| `sample/Packages/manifest.json` | 로컬 패키지와 기본 Unity 모듈 참조 |
| `sample/Packages/packages-lock.json` | 샘플 패키지 해석 결과 |
| `sample/ProjectSettings/ProjectVersion.txt` | 실행 스크립트가 읽는 Unity 버전 |

## 생성물과 로컬 설정

- `desktop/target/*`, `desktop/gen/*`, `native/obj/*`는 Cargo, Tauri와 MSVC가 생성한다. `artifacts/*`와 `app/*`은 패키징 결과와 압축 해제한 앱이다.
- `sample/Library/*`, `sample/Temp/*`, `sample/Logs/*`, `sample/obj/*`, `sample/UserSettings/*`, `sample/Build*/*`, `sample/ProjectSettings/*.asset`은 Unity가 생성하는 캐시·출력·기본 설정이다. 샘플에 별도 커스텀 설정이 필요해지면 해당 설정을 추적 대상으로 전환한다.
- `sample/*.csproj`, `sample/*.sln*`, `sample/.idea/*`, `sample/.vscode/*` 등 IDE 생성물과 개인 설정은 [.gitignore](../.gitignore)를 따른다.
