" Tells Vilex whether keys are commands or text, so that dd deletes a line instead of typing the letter with a bar.
" Vilex wrote this file, and takes it away again when you turn off its Vim menu item.
if exists('g:loaded_vilex') || !exists('*writefile')
  finish
endif
let g:loaded_vilex = 1
let s:file = '@FILE@'
" the Vim of Git for Windows has other process numbers than Windows
let s:id = has('win32unix') ? 0 : getpid()
let s:told = ''
let s:text = 0

function! s:Write(text) abort
  let l:word = a:text ? 'text' : 'commands'
  if l:word !=# s:told
    let s:told = l:word
    try
      call writefile([l:word . ' ' . s:id], s:file, 'S')
    catch
    endtry
  endif
endfunction

function! s:Tell(text) abort
  let s:text = a:text
  call s:Write(a:text)
endfunction

" Another window, a shell or another Vim may have written in between
function! s:Again() abort
  let s:told = ''
  call s:Write(s:text)
endfunction

" Insert, Replace, Select and Terminal take text. So do / and ?, but not :
function! s:Mode(mode) abort
  let l:first = a:mode[0]
  call s:Tell(l:first ==# 'c' ? getcmdtype() =~# '[/?@]' : l:first =~# "[iRsSt\<C-S>]")
endfunction

augroup vilex
  autocmd!
  autocmd VimEnter * call s:Again()
  autocmd VimLeave * call s:Write(1)
  if exists('##ModeChanged')
    autocmd ModeChanged * call s:Mode(v:event.new_mode)
  else
    autocmd InsertEnter * call s:Tell(1)
    autocmd InsertLeave * call s:Tell(0)
  endif
  if exists('##CmdlineEnter')
    autocmd CmdlineEnter * call s:Tell(expand('<afile>') =~# '[/?@]')
    autocmd CmdlineLeave * call s:Tell(0)
  endif
  autocmd FocusLost * call s:Write(1)
  autocmd FocusGained * call s:Again()
  if exists('##VimSuspend')
    autocmd VimSuspend * call s:Write(1)
    autocmd VimResume * call s:Again()
  endif
augroup END
