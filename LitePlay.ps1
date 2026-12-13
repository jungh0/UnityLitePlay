param(
  [ValidateSet('list','activate','sample','hide','show','logs','refresh','play','stop','restart','step','resume','pause','shot')]
  [string]$Action='list',
  [string]$Project=''
)
$ErrorActionPreference='Stop'
if ($IsMacOS) {
  $socket=[Net.Sockets.Socket]::new([Net.Sockets.AddressFamily]::Unix,[Net.Sockets.SocketType]::Stream,[Net.Sockets.ProtocolType]::Unspecified)
  $socket.Connect([Net.Sockets.UnixDomainSocketEndPoint]::new("$HOME/.LitePlay/commands.sock"))
  $pipe=[Net.Sockets.NetworkStream]::new($socket,$true)
} else {
  $pipe=[IO.Pipes.NamedPipeClientStream]::new('.', 'LitePlay.Commands.2', [IO.Pipes.PipeDirection]::InOut)
  $pipe.Connect(2000)
}
try {
  $writer=[IO.StreamWriter]::new($pipe,[Text.UTF8Encoding]::new($false))
  $writer.WriteLine((@{action=$Action.ToLowerInvariant();project=$Project} | ConvertTo-Json -Compress))
  $writer.Flush()
  $reader=[IO.StreamReader]::new($pipe)
  $response=$reader.ReadLineAsync()
  if (!$response.Wait(6000)) {throw "LitePlay timeout"}
  $response.Result
  if($response.Result -match '^\{"error":'){exit 1}
} finally { $pipe.Dispose() }
