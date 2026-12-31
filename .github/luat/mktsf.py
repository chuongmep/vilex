# mktsf.py NAME LOG < lines "app part of secs": the Windows jobs for the TSF trial
import sys
N,LOG=sys.argv[1:3]; J=[l.split() for l in sys.stdin if l.strip()]
open(f'/home/user/vilex/.github/workflows/{N}.yml','w').write(f'''name: {N}
on: {{ push: {{ branches: [claude/project-thread-fpzuo0], paths: [.github/workflows/{N}.yml] }} }}
permissions: {{ contents: read }}
jobs:
  build:
    runs-on: windows-2025
    timeout-minutes: 20
    steps:
      - uses: actions/checkout@v7
      - shell: bash
        run: cd tsf && export RUSTFLAGS="-C target-feature=+crt-static" && cargo build --release 2>&1 | tail -3 && mkdir out && cp target/release/vilex_tsf.dll target/release/vilex-tsf-setup.exe out/
      - uses: actions/upload-artifact@v7
        with: {{ name: tsf, path: tsf/out/* }}
      - shell: bash
        run: cd desktop && export RUSTFLAGS="-C target-feature=+crt-static"; cargo build --release 2>&1 | tail -1; mkdir -p out; cp target/release/vilex.exe out/
      - uses: actions/upload-artifact@v7
        with: {{ name: main, path: desktop/out/* }}
  windows:
    needs: build
    strategy:
      fail-fast: false
      matrix:
        include:
'''+''.join(f'          - {{ app: "{a}", part: {p}, of: {o}, secs: {s}, ver: {v}, pkg: "{e[0] if e and e[0]!='-' else ''}", only: "{e[1] if len(e)>1 else ''}" }}\n' for a,p,o,s,v,*e in J)+f'''    name: ${{{{ matrix.ver }}}} ${{{{ matrix.app }}}} ${{{{ matrix.pkg }}}} ${{{{ matrix.part }}}}
    runs-on: windows-2025
    timeout-minutes: 75
    env: {{ APP: "${{{{ matrix.app }}}}", PART: "${{{{ matrix.part }}}}", OF: "${{{{ matrix.of }}}}", PKG: "${{{{ matrix.pkg }}}}", ONLY: "${{{{ matrix.only }}}}", SECS: "${{{{ matrix.secs }}}}", VER: "${{{{ matrix.ver }}}}", LOG: "{LOG if LOG!='-' else ''}", DL: "${{{{ github.workspace }}}}/dl" }}
    steps:
      - uses: actions/checkout@v7
      - uses: actions/download-artifact@v8
        with: {{ name: "${{{{ matrix.ver }}}}", path: dl }}
      - run: powershell -NoProfile -ExecutionPolicy Bypass -File .github/luat/win.ps1; exit 0
''')
