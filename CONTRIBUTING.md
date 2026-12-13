# Contributing to LitePlay

Use the [bug report](.github/ISSUE_TEMPLATE/bug.yml) or [feature request](.github/ISSUE_TEMPLATE/feature.yml) template for public issues. Follow [SECURITY.md](SECURITY.md) for sensitive reports. Include reproduction steps, platform and results. Redact personal information and private game assets.

Run the checks below with Rust stable, Node.js 22+, Python 3 and PowerShell 7. For plugin changes, run `native\build.cmd` and the native verification steps below from an x64 MSVC Developer Command Prompt. Test input, pause, resume and orientation with the sample. Document untested platforms in the pull request.

## 기여와 릴리스

[개발 환경과 샘플](docs/06-development-and-deployment.md)을 준비한다. 오류 보고에는 OS, Unity 버전, 그래픽 API, 재현 순서와 결과를 포함한다. 로그의 개인 경로나 비공개 게임 내용은 제거한다. 민감한 보안 문제는 관리자에게 비공개로 전달한다.

## 변경 확인

Rust stable, Node.js 22 이상과 PowerShell 7에서 다음 명령을 실행한다. Windows에서 패키징만 할 때는 PowerShell 5.1을 사용하는 [Build.cmd](Build.cmd)도 지원한다.

```sh
cargo fmt --check --manifest-path desktop/Cargo.toml
cargo clippy --locked --manifest-path desktop/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path desktop/Cargo.toml
node --test scripts/install-ui.test.cjs
python scripts/check-public.py
pwsh -File scripts/package.ps1
```

[샘플](README.ko.md#샘플로-바로-디버깅)로 입력, 양방향 회전, 일시 정지와 재개, 재연결을 확인한다. 한 프레임 진행은 일시 정지 중에 [CLI](docs/04-protocol.md)의 `step`으로, 캡처는 화면 연결 후 `shot`으로 검사한다. 테스트한 플랫폼과 확인하지 못한 항목을 구분한다. 네이티브 플러그인을 변경한 경우 [빌드 안내](docs/06-development-and-deployment.md)에 따라 LitePlayFeed.dll을 갱신한다. [문서 관리 정책](docs/09-documentation-maintenance.md)을 따른다.

## Windows DLL

Unity를 닫고 x64 MSVC 환경에서 다음 명령을 PowerShell로 실행한다. 변경한 소스와 DLL을 함께 검토하고 체크섬을 갱신한다.

```powershell
.\native\build.cmd
if ($LASTEXITCODE) { throw 'Build failed' }
Get-FileHash native/Feed.cpp,unity-package/Runtime/LitePlayFeed.dll | ForEach-Object { $_.Hash + '  ' + (Split-Path $_.Path -Leaf) } | Set-Content -Encoding ASCII native/feed.sha256
pwsh -File native/verify.ps1 -RequireIdentical
```

## GitHub 릴리스

1. [Cargo](desktop/Cargo.toml)와 [UPM](unity-package/package.json)의 버전, Cargo.lock을 맞춘다. 두 Apache 라이선스 원문을 일치시킨다.
2. PR과 main push에서 [워크플로](.github/workflows/release.yml)가 Windows와 macOS의 Rust 및 UI 테스트를 실행하고 앱을 빌드한다. 일반 빌드는 Cargo의 저장소 주소를 사용한다. 버전 변경 시 양쪽 README와 패키지 안내의 설치 주소도 갱신한다. 로컬 ZIP과 체크섬은 `artifacts/build-<ID>/`에 생성된다. 샘플은 저장소에서 실행하며 ZIP에 넣지 않는다.
3. 릴리스가 승인된 커밋에 버전과 같은 새 태그를 push한다. 예를 들어 `git tag -a v0.1.0 -m "LitePlay 0.1.0"` 후 `git push origin v0.1.0`을 실행하면 **공개 프리릴리스가 자동 발행된다**. 콘텐츠 쓰기 권한이 있는 발행 작업은 두 빌드가 모두 통과한 뒤 체크섬을 검사한다.
4. 태그 빌드는 GITHUB_REPOSITORY와 GITHUB_REF_NAME을 사용한다. [패키징](scripts/package.ps1)이 LITEPLAY_GIT_URL을 설정하고 앱, INSTALL.txt와 릴리스 본문에 버전 고정 주소를 넣는다. `pwsh -File scripts/package.ps1 -Repository OWNER/REPOSITORY -Tag v0.1.0`으로 모의 빌드할 수 있다. 이 명령 자체는 업로드하지 않는다.
5. 게시 전에 `python scripts/check-public.py artifacts/build-<ID>`로 실제 빌드 폴더를 검사한다. 개인 계정 노출을 피하려면 저장소 소유자, 커밋 작성자·태그 서명과 공개 프로필을 확인한다. GitHub 보안 설정에서 비공개 취약점 신고를 활성화한다. `v0.*` 태그는 프리릴리스, 이후 버전은 일반 릴리스로 게시된다.
6. 릴리스에서 받은 ZIP과 URL로 별도 프로젝트에서 설치와 연결을 확인한다. macOS 결과물은 별도 창 실험판이며 Apple 공증 전이다. 기존 태그를 덮어쓰지 않는다.
