# kstyles 체인 버전 업그레이드 프롬프트 v8 (그대로 붙여넣기 — 이름·번호는 에이전트가 계산)


이 문서는 `github/homeass/pdfcraft`의 비공식 한글 체인을 **지금 버전 → 다음 버전**으로 올릴 때 쓰는 유일한 절차서다.
`kstyles14`(0.17.0)·`kstyles15`·`kstyles16`(0.18.0)·`kstyles17`(0.18.2)·`kstyles18`(0.19) ·`kstyles19`(0.20.0)·`kstyles20`(0.21.0)·`kstyles21`(0.21.1)·`kstyles22`(0.22.0)·`kstyles23`(0.23.1)까지 실제로 든 비용과 함정을 그대로 반영했다.
**아래 블록을 수정 없이 붙여넣으면 된다** — 버전·태그·브랜치·연번은 0단계에서 스스로 구한다.

```
- `github/homeass/pdfcraft`(한글 폰트·한글 OCR 체인 포크)의 한글 체인을 **현재 릴리스에서 다음 업스트림 릴리스로** 업그레이드해
 `v<다음버전>-kstyles<다음연번>`으로 배포한다. 세 플랫폼(macOS arm64 · Ubuntu x86_64 · Windows x64)은 전부 GitHub Actions
 네이티브 러너에서 빌드·검증하고 같은 태그에 부착한다(로컬 수동 산출물 금지).
- 이 Mac Studio의 `/Applications/PdfCraft.app`에 덮어쓰기 설치하고, 배포본 산출물로 실제 동작을 스모크 검증한다.
- 테스트 빌드이므로 서명·공증은 의도적 생략(ad-hoc/무서명)이다.
- 모든 게이트와 검증은 "증빙이 남는 명령"으로만 통과로 친다(로그·해시·diff·테스트 출력). 세션 md를 워크스페이스에 저장하고
 끝에 이 프롬프트를 최신 상태로 갱신해 남긴다.

## 0) 변수 자동 계산 (사람이 고치는 항목 없음)
REPO=/Volumes/ExternalSSD/Code/work/pdfcraft (재클론·새 워크트리 금지 — target/ 캐시 유지. 워크트리 경로는 반드시 /tmp 절대경로,
 리비트는 refs/remotes/<remote>/<branch> 한정 표기 — 저장소 안에 `origin/main` 같은 경로가 생기면 push가 엉뚱하게 실패한다.
 경로·리모트명은 머신마다 다르다: 이 Mac Studio는 `/Users/kyuhwanlee/Code/pdfcraft`에 `fork`=homeass(한글 포크),
 `origin`=storytold(업스트림) — 작업 전 `git remote -v`로 먼저 확정한다. **`gh`는 포크의 부모를 기본 저장소로 잡을 수 있다**
 (0.23.1 사이클: `gh release create`가 storytold로 가서 "tag not pushed" 실패). `gh repo view -q .nameWithOwner`로 확인하고,
 homeass면 `gh repo set-default homeass/pdfcraft`를 한 번 실행한 뒤 모든 `gh` 명령을 그 저장소 기준으로 쓴다.
 `target/` 캐시가 없으면 첫 게이트는 콜드 빌드다)
`git fetch --all --tags --prune` 후 아래를 계산해서 보고에 적는다:
- CUR_TAG  : 가장 최근 `v*-kstyles*` 태그가 가리키는 업스트림 베이스 (`git rev-parse <tag>^{}` 의 부모 사슬에서 version 확인)
- NEXT_TAG : `git tag | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | sort -V | tail -1` 이 CUR보다 새로우면 그것. 없으면 업그레이드 불요 — 중단하고 보고
- PREV_KSTYLES / NEXT_KSTYLES: `git tag | grep kstyles | sort -V | tail -1` 의 번호 + 1 (예: kstyles17 → kstyles18)
- PREV_BRANCH: 그 태그가 물려 있는 브랜치 (`git branch -r --contains <tag>` 로 찾되, `feat/*-kstyles*` 중 최신 것)
- BRANCH  : `feat/<NEXT_TAG의 major.minor>-kstyles<NEXT_KSTYLES>` (예: feat/18.4-kstyles18)
- BASE   : **베이스 후보를 검증**한다 — `git merge-base --is-ancestor $NEXT_TAG refs/remotes/upstream/main`
  - YES → BASE=refs/remotes/origin/main (포크 main을 upstream/main과 동기화하고 그 위에서 진행)
  - NO → 릴리스 태그가 trunk에 없는 경우(0.18.2가 그랬다). **오너에게 "릴리스 태그 vs trunk"를 물어 확정**하고,
      trunk 선택이 아니면 포크 main은 건드리지 않는다(워크플로가 이미 main에 등록돼 있어 dispatch에는 지장 없음).
- MB    : `git merge-base refs/remotes/origin/$PREV_BRANCH $BASE` (재이식 지점. 이 값과 커밋 수를 반드시 보고에 적는다)
- 콘텐츠 규모는 커밋 메시지로 추론하지 말 것: `git show --stat $NEXT_TAG` — "Release 0.18.2" 한 커밋이 186파일 +22,684/−1,874였다.

## 1) 겹침 사전 계산과 레인 배치
- 체인이 건드린 파일 ∩ 업스트림이 건드린 파일:
 `comm -12 <(git diff --name-only $MB..refs/remotes/origin/$PREV_BRANCH|sort) <(git diff --name-only <직전베이스> $NEXT_TAG|sort)`
- 레인: ①구현(재이식·충돌·게이트) ②리서치(겹침 파일별 "같은 함수/헝" 분류, 새 게이트, 이사·삭제 감지) ③오케스트레이터(저는 제 손으로
 게이트·산출물·라이브 확인을 재실행) 를 **병렬**로 돌린다. 리서치 결과가 구현보다 먼저 함정을 지적한 적이 많다.

## 2) 재이식
`git checkout -b $BRANCH refs/remotes/origin/$PREV_BRANCH` → `git rebase --onto $BASE $MB`
- 스쿼시 금지, 업스트림 커밋 재이식 금지(`--no-merges` 포트 커밋 수와 대조해 맞는지 확인).
- 같은 파일이 2연속 의미 충돌하면 스쿼시 3-way apply(`git diff $MB..origin/$PREV_BRANCH`를 $BASE에)로 전환하고 그 사실을 보고한다.
- 업스트림이 우리 기능을 흡수한 커밋이 있으면 그 커밋만 버린다(`git log <직전베이스>..$NEXT_TAG --grep`으로 확인).

## 3) 조용한 회귀(silent loss) — 반드시 개별 증명
자동 병합돼도 기능이 죽는다. 아래는 실제로 발생했던 항목들이라 **매 사이클마다** 증명한다:
- 각 실충돌 파일: `git diff $NEXT_TAG -- <파일>`이 **포트 추가분만** 보여주는지(업스트림 리팩터가 포트 코드를 삼킨 사례: kstyles15 `format_text_ui.rs`의 Tinos 프리뷰 — 테스트는 green이었음)
- 에디터 프리뷰 = 저장 서체: `the_editor_preview_draws_hangul_with_the_written_korean_face`·`…follows_family_weight_and_slant`
- 재타이핑 서체 보존: `korean_face_survives_a_retype_without_a_font_request`, `retyping_added_korean_text_keeps_its_face_through_tools`,
 `retyping_an_added_korean_paragraph_in_the_editor_keeps_its_face` (Type3 `/FontName`은 `Family-Style` 형식 유지 — 스타일이 빠지면
 이름→페이스 역조회가 조용히 None이 된다), 생성 Type3은 "임베드 프로그램 완성" 경로 금지(fsType 거부)
- 선택기 접근성 이름은 영문 패밀리(`family_option`), 한글 안내는 표시만 — 이걸 잃으면 업스트림 테스트가 깨진다
- **카탈로그/자산의 "이사"를 매번 의심**: 체인이 편집하던 파일이 새 베이스에 없으면(`git log --diff-filter=D -- <path>`) 데이터가 나간 것.
 0.18.2는 i18n 카탈로그를 `craft-i18n`(flatpak이 커밋을 핀)으로 옮겨 우리 한글 라벨 4행이 죽은 데이터가 되었고 `tr()` 영어 폴백으로
 테스트는 green이었다. 대응 패턴: 업스트림 핀·flatpak 핀을 **만지지 않고** 로컬 합성
 (`packaging/craft-i18n-korean-merge.sh` → `CRAFT_I18N_DIR`), 없으면 스킵 사유를 출력하도록 테스트를 고친다.
 새 합성 스크립트를 만들 땐 반드시 **빌드 산출물에 문자열이 들어가는지**로 끝까지 증명한다(단위 테스트 통과로는 부족).
- 자동 병합된 파일은 심볼 공존 검사(예: `korean_fallback`+`jbig2_work`, `is_korean`+`dict_in_place`, `"ko"`+`inherit`+`images_refused`,
 한글 렌더 테스트+신규 렌더 테스트, `mark_transactions`+한글 편집 테스트, parity 한글 행)
- **삭제/이사된 파일의 한글 헝크**: 0.23.1은 `crates/ui-egui/src/theme.rs`(+`theme/tests.rs`)를 삭제하고 폰트 API를 craft facade로 옮겼다.
 `git log --diff-filter=D`로 잡고, 헝크를 새 위치(`crates/ui-egui/src/fonts.rs`)로 **별도 커밋**으로 옮긴다. 리베이스가 "파일 삭제"를
 조용히 채택해도 나머지 테스트는 전부 green일 수 있다(0.23.1 실측).
- **생성 테이블/API 이름**: `CraftFont`→`EmbeddedFace`, `covers`→`has_script`. 워크플로가 생성 파일을 grep으로 세면
 (macOS의 `grep -c 'CraftFont {'`) 0으로 읽혀 **빌드 green 뒤 릴리스 단계에서** 실패한다. 0.23.1은 `EmbeddedFace {`로 교체.
- `FacesCx`에서 `over_interface`가 사라져 임베드 소스 한글이 인터페이스 폰트로 폴백하지 않는다 → 폴백은 craft Korean face로만 확인한다.
- **업스트림 CI에는 Kore 페이스가 없다**(craft-fonts 체크아웃이 일본어 등만 담는다). "병합 입력에 Kore 페이스가 있어야 한다" 단정은
 `CRAFT_FONTS_REQUIRED` 또는 실제 Kore 페이스가 있을 때만 하고, 없으면 스킵 사유를 출력해야 포크 main CI가 깨지지 않는다.
- **포트 커밋이 업스트림에 흡수되어 empty가 되면** 근거를 남기고 드롭한다(0.23.1: `install_source_fonts` 소멸, 업스트림 `source_faces`의
 `!choice_only` 필터가 동작을 이미 보존). `rev-list --count`로 조용한 삭제와 구분한다.

## 4) 생성파일 규칙
`ATTRIBUTION.md`는 `cargo xtask assets --write`로만(이름상 `ci`에 없지만 `license-check`가 전체 에셋 검증을 돌려 실효 게이트다;
0.18.2에서 번역 카탈로그의 sha 면제가 폐지되어 카탈로그 항목이 남으면 실패). `NOTICE`와 `LICENSES.toml`의 NOTICE 해시는 한 세트로
이동(`--write` 없음 — 업스트림이 해시 대상 문서를 바꿨을 때만 1줄 재감사, 이전 해시는 주석 보존). `Cargo.lock` 손편집 금지.

## 5) 게이트 (매 명령 `export PATH=$HOME/.cargo/bin:$PATH` — Homebrew rustc는 rust-version 미달.
##   `CRAFT_FONTS_DIR`+`CRAFT_FONTS_REQUIRED=1`, 카탈로그 합성이 있으면 `CRAFT_I18N_DIR`도. 양쪽 on/off 모두로 도는 것 포함)
`cargo check --workspace --all-targets` ·
`cargo check -p pdfcraft-ocr --target aarch64-apple-darwin --locked`(세 패키징 스크립트 모두 `--locked`) ·
`cargo test --release -p pdfcraft-render -p pdfcraft-edit --lib -- korean` · `cargo test --release -p pdfcraft-ocr --lib` ·
`cargo test -p pdfcraft-ui-egui --test it editing` · `--test it korean` · `--test it fonts` · `--test it ime_text` · `--lib i18n` ·
엔진 e2e `ocr_korean`(Vision 실호출, skip 아니어야 함) · 자동화 `retyping*` ·
`cargo test -p pdfcraft --bin pdfcraft flatpak`(핀 짝 테스트 — 하비가 `--bin`이라 필터로 못 찾기 일쑤) ·
`cargo xtask wasm`(build.rs의 wasm 한글 페이스 분기 — CI `cargo xtask ci`가 도는 게이트) ·
`cargo fmt --all -- --check` · `cargo clippy -p pdfcraft-ui-egui -p pdfcraft-edit -p pdfcraft-render -p pdfcraft-automation --all-targets -- -D warnings` ·
`cargo xtask assets`+`license-check`+`parity` · `actionlint`+`bash -n`(+ 워크플로 수정 시)

## 6) 표시/저장 이중 실측 (제가 직접, 레인 보고에 의존하지 않음)
- 저장: `page_add_text font=helvetica|times|courier` → `text_lines`가 `NanumGothic-Regular`/`HakgyoansimSangjangR-Regular`/`HakgyoansimChulseokbuTTF-Light`
 → `pdfcraft-cli render` PNG 3종 해시가 서로 다름
- 재타이핑 보존: `page_add_text font=times` → `text_edit`(font 인자 **없이**) → `text_lines`가 원본 페이스 유지
- 표시: 앱을 `--control`로 띄워 `ui.resize` → `edit.text` → 캔버스 클릭(pt 단위! 비트맵은 2×) → `ui.click label="Font"` →
 `ui.click label=Times|Courier|Helvetica`(행 클릭 성공을 위젯 id·콤보 값으로 확인) → `ui.type` → `ui.screenshot --out`** 필수**
 → 3종 해시 상이 + 시각 판정(눈으로 명조/고딕/타이피라이터 구별)
- 카탈로그 라벨: 빌드된 실행 파일에서 `나눔고딕`·`학교안심 상장`… 문자열 검출(임베드 증명) + `tr()` 해석 테스트

## 7) 배포는 편집이 아니라 dispatch
워크플로는 `tag`/`ref`/`version`/`label` **입력**을 받는다 → 새 연번은 코드 편집 없이 dispatch로 만든다:
`gh workflow run kstyles-macos.yml|kstyles-linux-deb.yml|kstyles-windows-zip.yml --ref $BRANCH -f tag=v<다음>-kstyles<다음연번> -f ref=$BRANCH [-f version=… -f label=…]`
- dispatch는 **`--ref`의 YAML**을 읽는다. 세 워크플로 모두 `--ref $BRANCH`로 통일한다(0.23.1부터 macOS도). `--ref main`을 쓰면
 main의 옛 YAML(예: `CraftFont {`를 세는 페이스 게이트)이 돌아 **빌드 green 뒤 릴리스 단계에서** 실패한다. 워크플로를 고쳤으면
 브랜치에 push하고, **`gh run rerun`은 원본 커밋의 YAML을 쓰므로** 수정 후엔 새 dispatch를 쓴다.
- `gh repo view`가 포크 부모(storytold)를 가리키면 `gh repo set-default homeass/pdfcraft`부터. 그래야 `gh release create/upload`가 홈에 붙는다.
- `gh release download`는 `-p/--pattern`을 반복 지정할 수 있다(문자열 배열). 같은 디렉토리에 다시 받을 땐 `--clobber`.
 `set -e` 아래 `pkill`·파일존재 시 `gh`의 반환값 1이 스크립트를 조용히 중단한다 → `|| true`.
- 커밋 이메일은 author/committer 모두 `biometal.dr@gmail.com`(GH007). 리베이스 후 `git log --format='%ce' $BASE..HEAD | sort -u`로 확인,
 어긋나면 `filter-branch --env-filter`로 정규화(트리는 0줄 차이여야 함) 후 재조립.
- 태그는 **빌드될 브랜치 팁**에 annotated로 만들고 push, 그 뒤에 릴리스 생성(자산 없이) → dispatch → 자산 부착.

## 8) 설치·확인 (Mac Studio)
- 새 백업: 직전 판을 `pdfcraft-kstyles<직전연번>-backup/`로 보존(영어 정식판·kmacos2 백업과 함께 3종 유지)
- 덮어쓰기: `rm -rf /Applications/PdfCraft.app && ditto <mounted>/PdfCraft.app /Applications/` (plain `ditto`는 병합 → 옛
 `Contents/Resources/models/*.rten` 잔여물이 `codesign --verify --strict`를 깬다)
- 확인: `--version` == `pdfcraft <버전> (kstylesNN)`, `CFBundleVersion` == `<버전>.kstylesNN`, strict 검증, `Resources/models` 4종+라이선스,
 실행(PID) 확인, 배포본 CLI(`PDFCRAFT_MODELS=/Applications/PdfCraft.app/Contents/Resources/models`)로 Vision 한글 스모크
 (`/private/tmp`등에 픽스처 재생성 — /tmp는 며칠 만에 정리된다), 저장 파일에서 한글 재추출
- 산출물 무결성: 릴리스에서 받아와 `sha256`을 저장소측 `digest`와 대조, `SHA256SUMS.txt`로 `-c`
- 잔여물 검사: `find /Applications/PdfCraft.app -name '*.rten*'`가 0개, 모델 4종+라이선스 존재, `codesign --verify --strict --deep`

## 9) 문서·마무리
- 각 자산 sha256을 `gh release view --json assets`의 `digest`로 교차 확인해 본문·README·`SHA256SUMS.txt`(자기 자신 제외)에 반영
- 세션 md: `PdfCraft-kstyles<NN>-<버전>-재이식-세션기록.md` + 디버그 리포트(검증 실패·방법 실수 포함)를 워크스페이스와 `Code/results/`에 저장,
 **끝에 이 프롬프트를 최신 버전으로 갱신**해 넣는다. 저장소 플레이북(이 파일)도 같은 커밋 범위에서 갱신.

## 알려진 함정 (kstyles14·15·16·17 실측)
| 함정 | 증상 | 대비 |
|---|---|---|
| 프리뷰가 저장 서체를 안 따라감 | 한글이 항상 나눔고딕으로 보임(저장은 정상) | 에디터 폰트 스택에 스타일 헤드 한글(`korean_writer_face`/`korean_preview_family`) |
| Type3 `/FontName`에 스타일 없음 | 이름→페이스 역조회가 조용히 None → 재타이핑 시 나눔 | `Family-Style`로 기록 + 라운드트립 테스트 |
| Type3를 "임베드 완성" 경로로 보냄 | `editing permissions prohibit editable outline embedding` | 생성 Type3는 싱글 스타일 경로 |
| 카탈로그 이주 | 라벨이 영어로 바뀌어도 테스트는 green | §3 이사 감지 + 로컬 합성(`CRAFT_I18N_DIR`) + 산출물 문자열 증명 |
| 표시 레이블이 접근성 이름을 삼킴 | `get_by_label("Times")` 실패(업스트림 테스트 파손) | 행 이름은 영문 패밀리, 안내는 표시만(`family_option`) |
| 베이스가 main에 없음 | "업스트림 머지"로 다른 내용 위로 재이식 | §0 `--is-ancestor` 검사 후 오너 결정 |
| "Release x.y.z"가 콘텐츠 커밋 | 드리프트 규모 오판 | `git show --stat <태그>` |
| 생성파일까지 업스트림이 변경 | `assets`/`license-check` 실패, sha 면제 폐지 | §4 규칙, 재생성만 허용 |
| `$GITHUB_ENV`에 경로 | `Invalid format '/…/bin'` | `$GITHUB_PATH` |
| 아티팩트 glob 과매칭 | `pdfcraft-*-…tar.gz`가 cli tarball까지 단정 실패 | `pdfcraft-[0-9]*-…` |
| macOS env 쌍 | `PDFCRAFT_VERSION` 빠지면 `CFBundleVersion=0.18.0.0.18.0`·이름에 라벨 없음 | VERSION+LABEL 둘 다(Linux는 LABEL만, Windows는 VERSION에 라벨) |
| dispatch는 main YAML | 브랜치에서 고쳐도 CI는 옛 단계로 빌드(라벨 합성이 CI에서 빠지는 등) | 워크플로 변경 시 main 반영 + 새 dispatch |
| 제어 채널 단위·인자 | 창 밖 클릭은 조용히 실패, `--out` 없으면 base64 유출 | pt 좌표·`ui.resize`, `screenshot --out` 필수 |
| `gh`/`pkill` 반환값 | `set -e` 아래 단계가 조용히 중단 | `--clobber`/`|| true` |
| `/tmp` 정리 | 며칠 뒤 픽스처·검증 산출물 소멸 | 매 사이클 재생성 스크립트 보유 |
| `ditto` 병합 설치 | 옛 `.rten` 잔여물로 strict 검증 실패 | `rm -rf` 후 복사 |
| Linux glibc 하한 | ubuntu-24.04 빌드는 22.04에서 실행 불가 | 본문에 명시, AppImage는 미증명이면 생략 |
| PIL 없는 python | 픽셀 비교 실패 | `sips -s format bmp` + 표준 라이브러리 |
| `gh run watch` 조기 종료 | 잡이 `in_progress`인데 exit 0 + `conclusion: ""` → 자산 없는 걸 성공으로 오인 | 상태 폴링(`--json status`가 `completed`일 때까지) + `gh release view --json assets`로 실제 부착 확인 |
| 카탈로그 임베드 위치 | CLI zip에서 라벨 0개 → 합성 누락으로 오판 | GUI 앱 바이너리(`Contents/MacOS/PdfCraft`)에서 검사 |
| `/tmp` 정리 + PIL 없는 python | 며칠 뒤 검증 픽스처·Pillow가 없어 스모크 실패 | 검증에는 저장소 픽스처 `crates/ocr/tests/data/fixture-ko.png`를 쓰고, 재생성이 필요하면 고정 스크립트를 워크스페이스에 보관 |
| 한글 IME | 스페이스 전까지 캐럿이 안 밀린다는 보고 | `ime_text`가 앱 경로 정상 증명 → 플랫폼 측, 실물 키보드 절차로 승부 |
| Actions 422 (저장소 비활성) | 수동 디스패치만 422, 예약 실행은 정상, 토큰은 다른 저장소에서 유효. `actions/permissions` API는 enabled라고 해도 막힘 | 설정에서 Actions 다시 활성화(사용자가 직접). 진단: 무관한 저장소에 동일 명령을 날려 토큰/저장소를 가른다. 재발하면 브라우저 Run workflow 버튼으로 교차 확인 |
| 디스패치 인자 오타 | `version` 구버전 → 설치본 버전 단정에서 탈락(빌드는 green이라 속기 쉽다) | dispatch 명령은 실행 전 `echo`로 전문 출력 후 실행. 버전 단정 실패 시 로그의 `VERSION:` env 줄부터 확인 |
| 백업 quarantine | `ditto`가 `com.apple.quarantine`을 그대로 복사 → 백업 앱 실행 시 Gatekeeper SIGKILL(137). strict 검증은 통과하므로 속기 쉽다 | 백업 직후 `xattr -cr <백업>`(`-dr`은 속성명 없이 실패한다) + `--version` 확인까지 해야 백업 완료 |
| 라이브 UI 하네스 무효 촬영 | `doc_save` 누락 → 빈 홈 화면에 타이핑(캔버스 blank), 클릭 미스로 에디터 미오픈, `inspect` 미확인 | 순서 고정: `open` 후 `state.documents` 비어 있지 않은지 → `edit.text` 활성화 → 타이핑 후 `inspect`에서 한글 확인 → 그때만 촬영. 한 에디터를 열어둔 채 선택기만 바꿔 3종 촬영 |
| 릴리스 태그 trunk 부재 재발 (0.18.2 이어 0.22.0) | `merge-base --is-ancestor` 양방향 NO, 태그는 `origin/release`에만 | 오너 확정 후 태그 기준 재이식, 포크 main 불변. 드리프트 규모도 함께 보고(0.22.0: 695파일/356커밋) |
| 대규모 unvendor 드리프트 | -110k행, `vendor/hayro*` 소멸 | `licenses/pdf-backend` 핀 + Cargo.lock 확인 후 포트 무관 선언. `vendor/` 잔존분과 혼동 금지 |
| 병렬 레인 에이전트 과금 실패 | 백그라운드 작업이 즉시 ERROR(크레딧 고갈) | 재시도 없이 직접 수행 선언. `rebase --continue`마다 `MARKERS=0` 게이트 |
| 충돌 마커 유령 커밋 | 마커 잔류 채 `git add`+continue → 깨진 커밋이 체인에 굳음 | 매 continue 전 `grep -rln "^<<<<<<< "` 검사. 사고 시 `rebase --abort` 후 처음부터(자동병합은 다시 붙는다) |
| fmt 전용 커밋 증발 | `--ours` 채택 시 empty → 카운트 70→69 | `rev-list --count` 대조 후 탈락분을 끝부분 폴백 커밋으로 복원 |
| `strings` 한글 미검출 | 멀티바이트 0개 → 합성 누락 오판 | python 바이트 계수(`data.count("나눔고딕".encode())`) |
| `shasum -c` CWD | bare 파일명이라 다른 디렉토리에서 전부 FAILED | `SHA256SUMS.txt`가 있는 디렉토리에서 실행 |
| 업스트림의 중복 패널 재구축 | ocr Settings 등 포트 블록과 통째로 충돌 | 업스트림 구조 유지 + 포트 델타(`language_available` 등)만 이식 |
| ko-카탈로그 루프 재구성 | `hangul` vec 선언 이동 → 구(舊) 분기 유지 시 미선언 컴파일 에러 | `cargo check`가 잡으면 `catalog("ko")` 별도 블록 기준으로 루프를 hangul 제외형으로 수정 |
| 제어 채널 메서드명 | `edit.text`가 아니라 `ui.command id=edit.edit_text` (`ui.click/ui.type/ui.screenshot/ui.inspect/ui.state`) | `ui.commands`로 먼저 확인. 클릭 단위는 pt(1.0 배율에선 px와 동일) |
| 삭제된 파일의 한글 헝크 | `theme.rs`가 사라졌는데 컴파일·테스트는 green(기능만 조용히 소실) | `--diff-filter=D` 확인 후 새 위치(`fonts.rs`)로 별도 커밋, 기능 테스트로 증명 |
| 생성 테이블 이름 변경 | 워크플로의 `grep -c 'CraftFont {'`가 0을 세어 **빌드 성공 후** 릴리스 실패 | `EmbeddedFace {` 등 새 심볼로 게이트 갱신, 생성 파일에서 직접 확인 |
| 업스트림 CI에 한글 페이스 없음 | "Kore 페이스 필수" 단정이 포크 main CI를 깬다 | `CRAFT_FONTS_REQUIRED`/Kore 존재 시에만 단정, 아니면 스킵 사유 출력 |
| `gh` 기본 저장소가 포크 부모 | `gh release create`가 storytold로 가 "tag not pushed" 404 | `gh repo set-default homeass/pdfcraft` 후 진행 |
| `it editing` 자동 OCR 실패 | 모델이 있으면 이미지 우클릭 메뉴에 `Recognize text`가 생겨 `can_undo()==None` 단정 실패 | 순정 `v<NEXT_TAG>` 워크트리 + 같은 `assets/models`로 대조해 환경성 확정(0.23.1 실측: 293 passed/1 failed 동일) |
```

## 상태 스냅샷 (2026-12-02)
`v0.23.1-kstyles23`(브랜치 `feat/23.1-kstyles23`, 태그 커밋 `f61a10c29`, 베이스 태그 `v0.23.1` — trunk 미포함 릴리스이므로
태그 기준, 포크 main 불변, 74커밋) 배포 완료 — 3종 네이티브 CI success(run `46800157649`·`46800162845`·`46800167615`),
릴리스 자산 11종 + 릴리스 본문 digest표. 설치본 `0.23.1 (kstyles23)` 실행 중, 배포 CLI로 Vision OCR 32 Hangul·3패밀리 렌더 재검증.
다음 사이클의 `NEXT_TAG`는 `git tag`로 계산한다(하드코딩 금지).
