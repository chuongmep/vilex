" Tells Vilex whether keys are commands or text, so that dd deletes a line instead of typing the letter with a bar.
" Vilex wrote this file, and takes it away again when you turn off its Vim menu item.
" On a computer without Vilex, reached over SSH or in WSL, copy this file as it is. It then tells the mode in the title of
" the window, which comes back to the computer with Vilex.
if exists('g:loaded_vilex') || !exists('*writefile')
  finish
endif
let g:loaded_vilex = 1
let s:file = '@FILE@'
let s:far = s:file[0] ==# '@' || !empty($SSH_CONNECTION)
" the Vim of Git for Windows has other process numbers than Windows
let s:id = has('win32unix') ? 0 : getpid()
let s:told = ''
let s:word = 'commands'
" Vim starts slowly, and its window may still be behind another one
let s:opened = ''
" the timer that will change the title
let s:late = 0
" the title Vim gives by itself
let s:usual = '%t%( %M%)%( (%{expand("%:~:h")})%) - VIM'

" commands: the keys are commands. insert: they are text until Esc. text: they are text
function! s:Write(word) abort
  if a:word !=# s:told
    let s:told = a:word
    if s:far
      if a:word ==# 'text' || !exists('*timer_start')
        " Vim may be about to end
        call s:Title(a:word)
      elseif !s:late
        " a macro or :normal may change the mode thousands of times: only the last one counts
        let s:late = timer_start(0, {-> s:Title(s:told)})
      endif
      return
    endif
    try
      call writefile([a:word . ' ' . s:id . s:opened], s:file, 'S')
    catch
    endtry
  endif
endfunction

" Adds vim:commands or vim:insert to the title, and takes it out again for text
function! s:Title(word) abort
  let s:late = 0
  let l:own = substitute(&titlestring, ' vim:\%(commands\|insert\)$', '', '')
  if a:word ==# 'text'
    let &titlestring = l:own ==# s:usual ? '' : l:own
  else
    if !&title
      " else Vim leaves Thanks for flying Vim in some terminals
      set title titleold=
    endif
    let &titlestring = (empty(l:own) ? s:usual : l:own) . ' vim:' . a:word
  endif
  " without this the title only changes some keys later
  redraw
endfunction

function! s:Tell(word) abort
  let s:word = a:word
  call s:Write(a:word)
endfunction

" Another window, a shell or another Vim may have written in between
function! s:Again() abort
  let s:told = ''
  call s:Write(s:word)
endfunction

function! s:Open() abort
  let s:opened = ' opened'
  call s:Again()
  let s:opened = ''
endfunction

" Insert, Replace, Select and Terminal take text. So do / and ?, but not :
function! s:Mode(mode) abort
  let l:first = a:mode[0]
  if l:first ==# 'c'
    call s:Tell(getcmdtype() =~# '[/?@]' ? 'insert' : 'commands')
  elseif l:first ==# 't'
    " Esc goes to the program in the terminal
    call s:Tell('text')
  else
    call s:Tell(l:first =~# "[iRsS\<C-S>]" ? 'insert' : 'commands')
  endif
endfunction

augroup vilex
  autocmd!
  autocmd VimEnter * call s:Open()
  autocmd VimLeave * call s:Write('text')
  if exists('##ModeChanged')
    autocmd ModeChanged * call s:Mode(v:event.new_mode)
  else
    autocmd InsertEnter * call s:Tell('insert')
    autocmd InsertLeave * call s:Tell('commands')
  endif
  if exists('##CmdlineEnter')
    autocmd CmdlineEnter * call s:Tell(expand('<afile>') =~# '[/?@]' ? 'insert' : 'commands')
    autocmd CmdlineLeave * call s:Tell('commands')
  endif
  if s:far
    " a window keeps its title, and other plugins may change it
    autocmd BufEnter * call s:Again()
  else
    autocmd FocusLost * call s:Write('text')
    autocmd FocusGained * call s:Again()
  endif
  if exists('##VimSuspend')
    autocmd VimSuspend * call s:Write('text')
    autocmd VimResume * call s:Again()
  endif
augroup END
