$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
try {
    $stream=[IO.BinaryReader]::new([Console]::OpenStandardInput())
    function Read-Part { [Text.Encoding]::UTF8.GetString($stream.ReadBytes($stream.ReadInt32())) }
    $settings=[Xml.XmlReaderSettings]::new()
    $settings.XmlResolver=$null
    $settings.Schemas.XmlResolver=$null
    $settings.ValidationType=[Xml.ValidationType]::Schema
    foreach($i in 1..4){
        $reader=[Xml.XmlReader]::Create([IO.StringReader]::new((Read-Part)))
        [void]$settings.Schemas.Add([Xml.Schema.XmlSchema]::Read($reader,$null))
        $reader.Dispose()
    }
    $settings.Schemas.Compile()
    $script:count=0
    $settings.add_ValidationEventHandler({
        param($sender,$eventArgs)
        $script:count++
        if($script:count -le 50){
            $ex=$eventArgs.Exception
            [Console]::WriteLine(('{0}:{1}  {2}' -f $ex.LineNumber,$ex.LinePosition,$ex.Message))
        }
    })
    $reader=[Xml.XmlReader]::Create([IO.StringReader]::new((Read-Part)),$settings)
    while($reader.Read()){}
    if($script:count){exit 1}
    [Console]::WriteLine('OK')
} catch { [Console]::WriteLine($_.Exception.ToString());exit 2 }

