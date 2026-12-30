using System;
using System.Diagnostics;
using System.Drawing;
using System.Windows.Forms;
using System.Threading;
using System.Runtime.InteropServices;
class Progress : Form {
 [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
 [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
 [DllImport("user32.dll")] static extern bool IsHungAppWindow(IntPtr h);
 readonly Process game;
 readonly Bitmap logo = LoadLogo();
 static Bitmap LoadLogo(){
  using(var stream=typeof(Progress).Assembly.GetManifestResourceStream("moonshine.png"))
  using(var original=Image.FromStream(stream)){
   var scaled=new Bitmap(174,62);
   using(var g=Graphics.FromImage(scaled)){
    g.InterpolationMode=System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;
    g.DrawImage(original,new Rectangle(0,0,174,62));
   }
   return scaled;
  }
 }
 protected override void Dispose(bool disposing){
  if(disposing){timer.Dispose();logo.Dispose();}
  base.Dispose(disposing);
 }
 volatile string latest;
 volatile bool closed;
 int ready,left,busy;
 bool world;
 readonly Stopwatch idle=Stopwatch.StartNew();
 readonly System.Windows.Forms.Timer timer=new System.Windows.Forms.Timer();
 protected override bool ShowWithoutActivation {get{return true;}}
 protected override CreateParams CreateParams {get{var p=base.CreateParams;p.ExStyle|=0x080000A0;return p;}}
 void Read(){
  try {string s;while((s=Console.ReadLine())!=null)latest=s;}
  catch(System.IO.IOException){}finally{closed=true;}
 }
 void Tick(object sender,EventArgs e){
  if(closed||game.HasExited){Application.Exit();return;}
  var s=latest;if(s==null)return;
  var a=s.Split(' ');if(a.Length!=4)return;
  ready=int.Parse(a[0]);left=int.Parse(a[1]);busy=int.Parse(a[2]);world=a[3]=="1";
  if(!world||left>0||busy>0)idle.Restart();
  game.Refresh();var h=game.MainWindowHandle;
  uint pid;GetWindowThreadProcessId(GetForegroundWindow(),out pid);
  if(h==IntPtr.Zero||IsIconic(h)||idle.ElapsedMilliseconds>3500||
     (world && pid!=game.Id && !IsHungAppWindow(h))){Hide();return;}
  var b=Screen.FromHandle(h).Bounds;Location=new Point(b.Left+(b.Width-Width)/2,b.Top+18);
  if(!Visible)Show();Invalidate();
  if(Environment.GetEnvironmentVariable("MOONSHINE_HUD_TEST")=="1" && left>20 && !System.IO.File.Exists("hud-test.png")){
   using(var bmp=new Bitmap(Width,Height)){DrawToBitmap(bmp,ClientRectangle);bmp.Save("hud-test.png");}
  }
 }
 protected override void OnPaint(PaintEventArgs e){
  var g=e.Graphics;
  g.DrawImageUnscaled(logo,7,21);
  g.DrawLine(Pens.DarkSlateGray,184,15,184,90);
  g.TranslateTransform(180,0);
  using(var small=new Font("Segoe UI",13,FontStyle.Bold,GraphicsUnit.Pixel))
  using(var big=new Font("Segoe UI",19,FontStyle.Bold,GraphicsUnit.Pixel)){
   g.DrawString(world?"BACKGROUND COMPILATION":"LOADING PIPELINES",small,Brushes.Turquoise,15,8);
   g.DrawString((DateTime.Now-game.StartTime).ToString(@"hh\:mm\:ss"),small,Brushes.WhiteSmoke,367,8);
   g.DrawString(ready+" built",big,Brushes.White,14,30);
   g.DrawString(left+" pending",big,Brushes.White,156,30);
   g.DrawString(busy+" active",big,Brushes.Turquoise,331,30);
   g.FillRectangle(Brushes.DarkSlateGray,17,64,416,6);
   if(ready+left>0)g.FillRectangle(Brushes.Turquoise,17,64,(int)(416.0*ready/(ready+left)),6);
   g.DrawString("Pipelines requested so far  /  total may grow",small,Brushes.LightGray,15,77);
  }
 }
 Progress(Process proc){
  game=proc;FormBorderStyle=FormBorderStyle.None;ShowInTaskbar=false;TopMost=true;
  DoubleBuffered=true;BackColor=Color.FromArgb(14,23,38);Opacity=.96;
  StartPosition=FormStartPosition.Manual;ClientSize=new Size(630,105);
  new Thread(Read){IsBackground=true}.Start();
  timer.Interval=250;timer.Tick+=Tick;timer.Start();
 }
 [STAThread] static void Main(string[] a){
  Application.EnableVisualStyles();if(a.Length!=1)return;
  try{Application.Run(new Progress(Process.GetProcessById(int.Parse(a[0]))));}catch(ArgumentException){}
 }
}
