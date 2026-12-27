reg delete "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\wsl.exe" /f | Out-Null
$env:WSL_UTF8='1'; wsl --version | Select-Object -First 2; wsl --set-default-version 1
curl.exe -sfL -o "$env:RUNNER_TEMP\ub.tar.gz" https://cloud-images.ubuntu.com/wsl/releases/24.04/current/ubuntu-noble-wsl-amd64-wsl.rootfs.tar.gz; (Get-Item "$env:RUNNER_TEMP\ub.tar.gz").Length
wsl --import ub C:\ub "$env:RUNNER_TEMP\ub.tar.gz" --version 1; wsl -l -v
Copy-Item far.vim,slow.py C:\; ssh-keygen -q -t ed25519 -N '""' -f C:\kfar; icacls C:\kfar /inheritance:r /grant "$($env:USERNAME):F" | Out-Null
[IO.File]::WriteAllText('C:\set.sh', (@'
export DEBIAN_FRONTEND=noninteractive; (apt-get update; apt-get install -y vim neovim openssh-server) 2>&1 | tail -2
for d in ~/.vim/plugin ~/.local/share/nvim/site/plugin; do mkdir -p $d; tr -d '\r' < /mnt/c/far.vim > $d/vilex.vim; done
mkdir -p ~/.ssh /run/sshd; tr -d '\r' < /mnt/c/kfar.pub > ~/.ssh/authorized_keys; chmod 700 ~/.ssh; chmod 600 ~/.ssh/authorized_keys; ssh-keygen -A; vim --version | head -1; nvim --version | head -1
'@).Replace("`r",''))
wsl -d ub -u root -- bash /mnt/c/set.sh
$h=@{WindowStyle='Hidden'}; Start-Process wsl.exe -ArgumentList '-d ub -u root -- /usr/sbin/sshd -D -p 2222 -o UsePAM=no' @h; Start-Process python -ArgumentList 'C:\slow.py 2280 80' @h; Start-Sleep 4
ssh -i C:\kfar -p 2280 -o StrictHostKeyChecking=no -o UserKnownHostsFile=NUL -o LogLevel=ERROR root@127.0.0.1 'echo ssh works $SSH_CONNECTION; ls ~/.vim/plugin'
