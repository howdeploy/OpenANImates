# Open galley behind the sofa. The worktop faces +X. Keep the two sockets at
# x=-3.39 and the dining table's east edge clear for the mug and remote.
part("Kitchen")
sage="solid.84aaa1"
slate="metal.38444d"
celadon="enamel.82aba0"
milk="enamel.fff3dc"
terracotta="enamel.d96b54"
stone="ceramic.ffffff"
brass="metal.d6a361"
porcelain="print.ffffff"
indigo="fabric.ffffff"
sea="enamel.296572"

def kitchen_label(text,x,y,z,w,h,mat):
    legend(text,(x,y,z),(0,0,-1),(0,1,0),w,h,mat)

def pull(x,y,z,half,vertical=False,metal=brass):
    def at(depth,along):
        return (x+depth,y+(along if vertical else 0),z+(0 if vertical else along))
    for end in (-half,half):
        tube([at(-.002,end),at(.005,end),at(.008,end)],[.016,.016,.011],metal,16)
    arc([at(.005,-half),at(.054,-half),at(.054,half),at(.005,half)],.007,metal,12)

def shaker(x,y,z,h,w,tone):
    # The four stiles stand proud of a recessed panel. Leave a dark reveal between doors.
    box((x-.016,y,z),(.032,h,w),tone,.004)
    for s in (-1,1):
        box((x+.005,y,z+s*(w-.044)/2),(.013,h-.004,.044),tone,.003)
        box((x+.005,y+s*(h-.044)/2,z),(.013,.044,w-.088),tone,.003)

# Recess the carcass at the bowl and the oven instead of filling the cabinets to the stone.
box((-3.637,.051,6.531),(.526,.102,3.616),slate,.007)
box((-3.637,.103,6.531),(.59,.032,3.674),walnut,.006)
box((-3.881,.492,6.531),(.055,.758,3.666),walnut)
for i in range(7):
    box((-3.609,.49,4.6975+.611*i),(.6,.763,.026),walnut,.004)
for i in range(6):
    z=5.003+.611*i
    if i==4: continue
    box((-3.32,.49,z),(.06,.746,.604),"wood.785846",.003)
    if i in (0,3):
        for y,h in ((.253,.269),(.513,.236),(.749,.221)):
            box((-3.272,y,z),(.041,h,.601),celadon,.006)
            if i or y<.7: pull(-3.252,y+.024,z,.094)
    else:
        shaker(-3.259,.489,z,.742,.601,celadon)
        pull(-3.259,.728,z+(.216 if i==1 else -.216),.074,True)
for z in (4.686,8.376):
    box((-3.58,.485,z),(.66,.756,.029),celadon,.006)

# A rolled stone nose runs the whole length, with just one cutout in the worktop.
sx,sz=-3.58,5.614
for x,w,z0,z1 in ((-3.856,.15,4.66,8.409),(-3.58,.402,4.66,5.324),
                  (-3.58,.402,5.904,8.409),(-3.309,.14,4.66,8.409)):
    box((x,.898,(z0+z1)/2),(w,.06,z1-z0),stone)
edge=[(-3.239,.868),(-3.232,.87),(-3.228,.874),(-3.227,.879),
      (-3.227,.917),(-3.228,.922),(-3.232,.926),(-3.239,.928)]
grid(64,len(edge)-1,lambda u,v:(*edge[round(v*(len(edge)-1))],4.66+3.749*u),stone,True)
for z in (4.66,8.409):
    geometry([(x,y,z) for x,y in edge],[tuple(range(len(edge)))],stone)
box((-3.903,.961,6.5345),(.041,.066,3.748),stone,.006)
# Roll the flange back into the recess. The strainer sits at the low point of the sloping bowl.
vessel(sx,sz,[(.926,.226,.319),(.932,.226,.319),(.936,.222,.315),
       (.936,.201,.291),(.932,.195,.285),(.917,.192,.282),
       (.795,.183,.272),(.775,.179,.268),(.762,.164,.253),(.757,.146,.231),
       (.75,.063,.071),(.748,.052,.054)],"metal.b9cdd0",.265,64)
for y,r,tone in ((.748,.074,slate),(.7495,.052,silver),(.751,.037,slate),(.752,.029,silver)):
    tube([(sx,y-.004,sz),(sx,y,sz)],r,tone,36)
for j in range(10):
    a=j*tau/10
    bulb((sx+.021*cos(a),.752,sz+.021*sin(a)),(.005,.0013,.0026),ink,8,4,R("Y",-a))
ring((sx,.751,sz),.043,.002,silver)
# Mixer, rotating collar, lever and aerator.
lathe((-3.844,.928,sz),[(0,.036),(.009,.036),(.014,.033),(.018,.029),
      (.114,.029),(.12,.026),(.123,.021),(.19,.019)],brass)
for y,r in ((.953,.029),(1.043,.029),(1.093,.019)):
    ring((-3.844,y,sz),r,.0019,slate)
arc([(-3.844,1.116,sz),(-3.844,1.356,sz),(-3.599,1.358,sz),(-3.599,1.154,sz)],.019,brass,24,28)
lathe((-3.599,1.096,sz),[(0,.01),(0,.021),(.005,.024),(.046,.025),(.06,.019)],slate,24)
ring((-3.599,1.108,sz),.024,.002,brass)
tube([(-3.844,1.001,sz),(-3.844,1.001,5.56)],.018,brass,18)
tube([(-3.844,1.001,5.565),(-3.806,1.083,5.565)],[.008,.005],brass,12)
bulb((-3.806,1.083,5.565),(.005,.005,.005),brass,12,6)

# Draining tray with raised beading, slatted ash insert and two inverted cups.
vessel(-3.54,5.016,[(.928,.224,.219),(.947,.226,.219),(.952,.223,.216),
       (.952,.215,.208),(.938,.207,.201),(.937,.001,.001)],sea,.29,40)
for x in (-3.69,-3.39):
    box((x,.9395,5.016),(.021,.006,.382),walnut,.002)
for j in range(10):
    box((-3.54,.95,4.841+.039*j),(.396,.017,.024),ash,.004)
for j,tone in enumerate((terracotta,milk)):
    z=4.94+.156*j
    lathe((-3.562,.959,z),[(0,.042),(.006,.045),(.073,.039),(.086,.033),
          (.09,.027),(.096,.026),(.096,.019),(.09,.018),(.09,0)],tone,26)
    arc([(-3.521,.973,z),(-3.466,.973,z),(-3.473,1.034,z),(-3.525,1.025,z)],.006,tone,10)
    ring((-3.562,.966,z),.045,.0019,sea)

# Built-in oven. The glass sits in front of the metal racks, behind the pull.
oz=7.447
box((-3.75,.48,oz),(.231,.704,.575),"solid.1f2636",.008)
box((-3.433,.162,oz),(.397,.09,.582),slate,.012)
for side in (-1,1):
    box((-3.453,.418,oz+side*.263),(.422,.509,.065),slate,.005)
    for y in (.302,.404,.506):
        tube([(-3.64,y,oz+side*.225),(-3.308,y,oz+side*.225)],.005,silver,8)
for y in (.311,.515):
    for k in range(7):
        x=-3.631+.05*k
        tube([(x,y,oz-.23),(x,y,oz+.23)],.003,silver,8)
for s in (-1,1):
    box((-3.249,.409,oz+s*.251),(.043,.521,.092),black,.007)
for y,h in ((.201,.13),(.621,.123)):
    box((-3.25,y,oz),(.047,h,.584),black,.007)
quad([(-3.223,.57,oz+.21),(-3.223,.57,oz-.21),(-3.223,.26,oz-.21),(-3.223,.26,oz+.21)],"glass.546686")
box((-3.255,.775,oz),(.065,.17,.592),"metal.71818b",.008)
box((-3.22,.775,oz),(.009,.096,.204),ink,.004)
kitchen_label("12:00",-3.214,.777,oz,.116,.039,"solid.b3ddd0")
for side in (-1,1):
    z=oz+side*.209
    tube([(-3.223,.774,z),(-3.211,.774,z),(-3.185,.774,z),(-3.181,.774,z)],
         [.041,.04,.034,.031],black,24)
    tube([(-3.182,.774,z),(-3.178,.774,z)],.029,silver,24)
    box((-3.177,.793,z),(.004,.016,.004),slate,.001)
    for k in range(-4,5):
        a=k*.52
        box((-3.221,.774+.054*cos(a),z+.054*sin(a)),(.005,.01,.0023),ivory,0,R("X",a))
    tube([(-3.236,.624,z),(-3.173,.624,z)],.012,silver,16)
tube([(-3.171,.624,oz-.235),(-3.171,.624,oz+.235)],.014,silver,20)
tube([(-3.171,.624,oz-.187),(-3.171,.624,oz+.187)],.015,walnut,20)

# Flush induction top with etched heat zones and touch marks.
box((-3.566,.934,oz),(.531,.012,.604),silver,.005)
box((-3.566,.942,oz),(.526,.009,.598),"enamel.1c3041",.004)
for s in (-1,1):
    z=oz+s*.144
    for radius in (.083,.119):
        ring((-3.63,.947,z),radius,.0013,"metal.738f9e",48)
    for a in range(4):
        v=V((cos(pi*a/2),0,sin(pi*a/2)))
        tube([V((-3.63,.947,z))+v*r for r in (.11,.13)],.0012,silver,6)
    box((-3.385,.947,z),(.0023,.001,.131),silver)
    for k in range(7):
        box((-3.385,.948,z+(k-3)*.021),(.009,.001,.002),ivory)
    for sign in (-1,1):
        box((-3.385,.948,z+.092*sign),(.002,.001,.016),ivory)
    box((-3.385,.948,z+.092),(.016,.001,.002),ivory)
ring((-3.385,.948,oz),.012,.0013,ivory,20)
box((-3.393,.948,oz),(.017,.002,.002),ivory)

# Glazed casserole, rolled rim, domed lid, knob and two short loop handles.
pot=(-3.63,.947,oz+.144)
lathe(pot,[(0,0),(0,.073),(.005,.087),(.014,.093),(.024,.096),(.095,.097),
      (.104,.102),(.11,.101),(.111,.095),(.107,.088)],terracotta,44)
ring((pot[0],1.055,pot[2]),.101,.0025,slate,44)
lathe(pot,[(.108,.097),(.113,.097),(.12,.089),(.136,.068),(.145,.042),(.147,0)],terracotta,44)
lathe(pot,[(.146,.017),(.154,.015),(.163,.024),(.173,.025),(.177,.021),(.177,0)],walnut,28)
for s in (-1,1):
    arc([(-3.678,1.027,pot[2]+s*.08),(-3.68,1.048,pot[2]+s*.145),
         (-3.58,1.048,pot[2]+s*.145),(-3.582,1.027,pot[2]+s*.08)],.009,terracotta,12)

# The canopy has its own gap between the cupboards, with a telescoping duct above it.
box((-3.756,2.446,oz),(.244,1.108,.312),"metal.8c9ca3",.012)
box((-3.781,2.174,oz),(.306,.561,.35),silver,.014)
vessel(-3.667,oz,[(1.706,.226,.312),(1.706,.253,.34),(1.72,.262,.345),(1.754,.262,.345),
       (1.767,.251,.34),(1.864,.165,.204,0,-.093),(1.901,.145,.176,0,-.114)],
       "metal.b1c3c6",.24,56)
box((-3.667,1.71,oz),(.499,.012,.666),slate,.005)
for s in (-1,1):
    z=oz+s*.139
    box((-3.688,1.702,z),(.283,.01,.258),"grille.536575",.004)
    box((-3.495,1.703,z),(.036,.012,.244),"lit.ffefca",.004)
box((-3.402,1.737,oz),(.009,.029,.233),black,.004)
for k in range(5):
    tube([(-3.399,1.737,oz+.04*(k-2)),(-3.393,1.737,oz+.04*(k-2))],.006,silver,12)

# Thin glazed splashback. No continuous shelf or strip running through the hood.
box((-3.928,1.355,6.532),(.021,.855,3.744),"tile.ffffff",.003)
for a,b in ((4.681,7.079),(7.816,8.382)):
    z=(a+b)*.5
    box((-3.732,1.596,z),(.39,.057,b-a),ash,.006)
    box((-3.563,1.562,z),(.019,.011,b-a-.028),"lit.ffe8b6",.003)
    box((-3.74,2.526,z),(.399,.042,b-a+.008),ash,.006)
    box((-3.918,2.067,z),(.025,.898,b-a),walnut,.004)
for z,w,handed in ((4.981,.588,1),(5.578,.588,-1),(8.099,.554,-1)):
    box((-3.739,2.067,z),(.359,.883,w),ash,.006)
    shaker(-3.529,2.066,z,.873,w,milk)
    pull(-3.529,1.762,z+handed*(w/2-.076),.058,True)

# Open oak niche with a back, shelves and jambs.
for z in (5.897,7.06):
    box((-3.735,2.065,z),(.39,.885,.033),ash,.004)
box((-3.733,1.992,6.4785),(.392,.035,1.142),ash,.004)
for i,(label,tone,h) in enumerate((("TEA",sea,.164),("COFFEE",terracotta,.217),("SUGAR",milk,.192))):
    x,z=-3.692,6.047+i*.221
    lathe((x,1.625,z),[(0,.06),(.005,.074),(.015,.081),(h-.01,.081),
          (h,.075),(h,.064)],tone,36)
    lathe((x,1.625+h,z),[(-.004,.073),(0,.083),(.017,.083),(.021,.079),(.021,0)],walnut,32)
    ring((x,1.625+h,z),.081,.002,brass,32)
    box((x+.08,1.625+h*.51,z),(.009,.058,.103),ivory,.004)
    kitchen_label(label,x+.0855,1.625+h*.51,z,.079,.017,ink)
for i,tone in enumerate((milk,sea,milk,sea)):
    p=(-3.705,1.625+.033*i,6.834)
    lathe(p,[(0,.042),(.009,.048),(.017,.065),(.062,.103),(.096,.117),
          (.099,.117),(.099,.11),(.065,.098),(.019,.047),(.017,0)],tone,36)
    ring((p[0],p[1]+.097,p[2]),.116,.0021,brass)
# Rounded tea storage with hand-painted yuzu caddies and dark hardwood lids.
for z,h,tone in ((6.12,.286,porcelain),(6.416,.216,celadon),(6.813,.323,porcelain)):
    x=-3.72
    edge_tone=milk if tone==porcelain else tone
    lathe((x,2.01,z),[(0,.07),(.005,.093),(.024,.105)],edge_tone,40)
    grid(40,4,lambda u,v:(x+.105*cos(u*tau),1.966+h-v*(h-.068),z+.105*sin(u*tau)),tone)
    lathe((x,2.01,z),[(h-.044,.105),(h-.02,.101),(h-.008,.084),(h,.079)],edge_tone,40)
    lathe((x,2.01+h,z),[(-.003,.078),(.007,.088),(.02,.086),(.023,.018),
          (.039,.018),(.048,.025),(.061,.019),(.062,0)],walnut,32)
    ring((x,2.01+h+.004,z),.086,.002,brass)
# End-grain boards with handles and hanging eyelets resting on the back rail.
for x,z,w,h,mat in ((-3.858,6.173,.279,.326,walnut),(-3.807,6.289,.227,.268,ash)):
    box((x,.928+h*.5,z),(.032,h,w),mat,.015)
    box((x,.958+h,z),(.031,.108,.073),mat,.014)
    tube([(x+.014,.988+h,z),(x+.017,.988+h,z)],.013,slate,20)
    tube([(x+.016,.988+h,z),(x+.018,.988+h,z)],.009,walnut,16)

# Brass wall rail and three kitchen tools, each hung by its own eye.
for z in (6.478,7.021):
    tube([(-3.928,1.481,z),(-3.813,1.481,z)],.01,brass,12)
tube([(-3.815,1.481,6.451),(-3.815,1.481,7.05)],.009,brass,14)
for i in range(3):
    z=6.602+.151*i
    tube([(-3.815+.02*cos(j*tau/20),1.481+.02*sin(j*tau/20),z) for j in range(21)],.0035,slate,8)
    tube([(-3.815,1.463,z),(-3.815,1.31,z),(-3.815,1.244,z)],[.01,.012,.005],ash,12)
    if i==0:
        bulb((-3.8,1.201,z),(.021,.059,.037),ash,20,10,R("Z",.32))
    elif i==1:
        for s in (-1,0,1):
            box((-3.815,1.191,z+s*.026),(.008,.099,.017),celadon,.003)
        box((-3.815,1.244,z),(.011,.026,.072),celadon,.004)
    else:
        for a in range(4):
            path=[V((-3.815,1.246-.114*sin(j*pi/24),z))+R("Y",a*pi/4)@V((.037*sin(j*tau/24),0,0))
                  for j in range(25)]
            tube(path,.0017,silver,7)
# Hand soap on the dry side and a small potted herb.
lathe((-3.756,.928,5.988),[(0,.03),(.005,.042),(.119,.042),(.137,.039),
      (.149,.022),(.16,.018),(.16,0)],celadon,26)
lathe((-3.756,1.086,5.988),[(0,.02),(.015,.02),(.017,.007),(.034,.007)],brass,20)
arc([(-3.756,1.116,5.988),(-3.749,1.132,5.988),(-3.711,1.135,5.988),
     (-3.695,1.12,5.988)],.005,slate,10)
plant(-3.579,.928,8.133,.953)

# A folded towel follows the top drawer rail around the rod and hangs on both sides.
for s in (-1,1):
    tube([(-3.26,.775,5.003+s*.162),(-3.2,.775,5.003+s*.162)],.009,brass,12)
tube([(-3.2,.775,4.827),(-3.2,.775,5.179)],.009,brass,16)
def tea_towel(u,v):
    z=5.003+.234*(u-.5)
    ripple=.006*sin(6*pi*u+.53)+.003*cos(15*pi*u)
    return (-3.19+v*ripple,.775-v*(.354+.008*sin(u*tau)),z)
grid(24,12,tea_towel,indigo)
grid(24,10,lambda u,v:(-3.2+.01*cos(pi*v),.775+.01*sin(pi*v),5.003+.234*(u-.5)),sea)
grid(24,8,lambda u,v:(-3.21+.004*v*sin(6*pi*u),.775-.237*v,5.003+.234*(u-.5)),sea)
for v in (.922,.956):
    tube([V(tea_towel(j/24,v))+V((.001,0,0)) for j in range(25)],.0014,stitch,6)

# Cream two-door refrigerator with a recessed toe grille, gaskets and stand-off handles.
fz=4.217
box((-3.553,1.052,fz),(.738,1.984,.842),"enamel.b5cac5",.045)
box((-3.48,.052,fz),(.686,.096,.748),slate,.012)
box((-3.135,.059,fz),(.022,.064,.677),"grille.647779",.005)
for y,h,lever in ((.443,.684,.579),(1.414,1.23,1.184)):
    box((-3.161,y,fz),(.069,h-.021,.792),slate,.022)
    box((-3.092,y,fz),(.14,h,.825),milk,.046)
    for s in (-1,1):
        cy=lever+s*.136
        tube([(-3.032,cy,4.522),(-3.005,cy,4.522),(-2.976,cy,4.522)],[.024,.019,.012],brass,16)
    tube([(-2.977,lever-.164,4.522),(-2.977,lever+.164,4.522)],.013,brass,20)
    tube([(-2.977,lever-.124,4.522),(-2.977,lever+.124,4.522)],.014,walnut,20)
for y in (.2,.702,.935,1.892):
    tube([(-3.171,y-.045,3.825),(-3.171,y+.045,3.825)],.019,silver,16)

# A postcard from the coast, a clipped grocery list and a small enamel fruit magnet.
fp=V((-3.02,1.557,4.308))
tilt=R("X",-.126)
box(fp,(.005,.223,.181),ivory,.002,tilt)
quad([fp+tilt@V((.0035,y,z)) for y,z in ((.1,.08),(.1,-.08),(-.066,-.08),(-.066,.08))],"poster.ffffff")
box((-3.019,1.467,4.07),(.006,.209,.154),"solid.f8e5ad",.002)
for j,item in enumerate(("MILK","TEA","YUZU")):
    y=1.504-j*.047
    box((-3.015,y,4.119),(.002,.011,.011),terracotta,.001)
    kitchen_label(item,-3.015,y,4.06,.07,.017,ink)
for y,z,tone in ((1.644,4.318,sea),(1.558,4.074,terracotta)):
    tube([(-3.019,y,z),(-3.007,y,z),(-3.004,y,z)],[.019,.019,.014],tone,20)
bulb((-3.014,1.796,4.026),(.014,.036,.039),"enamel.f2aa3d",16,10)
bulb((-3.014,1.839,4.007),(.009,.011,.026),celadon,14,8,R("X",.46))

part("DiningTable")
dx,dz=-1.568,6.252
box((dx,.744,dz),(1.116,.069,1.356),ash,.03)
box((dx,.696,dz),(1.004,.042,1.233),walnut,.014)
for s in (-1,1):
    box((dx+.397*s,.653,dz),(.034,.083,1.029),walnut,.006)
    box((dx,.653,dz+.501*s),(.798,.083,.034),walnut,.006)
    for t in (-1,1):
        a,b=V((dx+s*.441,.008,dz+t*.554)),V((dx+s*.376,.71,dz+t*.494))
        tube([a,a.lerp(b,.09),a.lerp(b,.8),a.lerp(b,.92),b],[.026,.03,.046,.054,.054],walnut,22)
        tube([a,a.lerp(b,.039)],[.027,.029],brass,18)
        tube([(a.x,0,a.z),a],.026,slate,16)
# Follow the tabletop corner by arc length. The two short falls clear the chairs.
vx=dx-.205
def runner(u,v):
    d=abs(2*v-1)*.79
    a=min(max(d-.648,0)/.0365,pi/2)
    fall=max(0,d-.648-.0365*pi/2)
    pleat=.051*sin(6*pi*u)+.033*sin(11*pi*u)
    y=.7485+.0365*cos(a)-fall*(1+pleat)
    z=min(.648,d)+.0365*sin(a)+fall*(.04+pleat)
    return (vx+.344*(u-.5),y,dz+(z if v>.5 else -z))
grid(24,92,runner,indigo,True)
for u in (.029,.971):
    tube([runner(u,j/92) for j in range(93)],.0016,stitch,7)
for v in (.011,.019,.981,.989):
    tube([runner(j/24,v) for j in range(25)],.0014,stitch,6)
# Low fruit bowl on a turned foot. Keep the two place settings unobstructed.
fz=dz+.36
lathe((vx,.785,fz),[(0,.047),(.008,.048),(.013,.046),(.019,.066),
      (.041,.108),(.076,.133),(.08,.13),(.079,.126),(.045,.102),
      (.024,.062),(.022,0)],milk,44)
ring((vx,.863,fz),.13,.002,sea,44)
for j in range(4):
    a=j*tau/3+.26
    r=.058 if j<3 else 0
    x,z=vx+r*cos(a),fz+r*sin(a)
    y=.856 if j<3 else .916
    bulb((x,y,z),(.047,.04,.047),("solid.ee922e","solid.f3ba45")[j%2],20,12)
    tube([(x,y+.038,z),(x,y+.046,z)],.003,"leaf.617b49",8)
    bulb((x+.019,y+.046,z),(.025,.003,.011),"leaf.698857",12,6,R("Z",.22))
lathe((vx,.785,dz),[(0,0),(.003,.051),(.032,.078),(.091,.081),(.132,.053),
    (.178,.033),(.186,.036),(.19,.033),(.19,.025),(.187,.023),(.154,.023)],sea,48)
ring((vx,.973,dz),.034,.0018,brass)
ring((vx,.818,dz),.078,.0017,brass)
tube([(vx,.943,dz),(vx,.949,dz)],.0235,"solid.345850",32)
for j in range(5):
    # Keep the bundle inside the 23 mm neck until it clears the rolled lip.
    radial=V((cos(j*2.39),0,sin(j*2.39)))
    lip=V((vx,.989,dz))+.011*radial
    x,_,z=V((vx,0,dz))+(.084+.017*cos(j))*radial
    y=1.124+.053*cos(j)
    tube([lip-V((0,.043,0)),lip],.003,"leaf.5c8864",8)
    arc([lip,lip+V((0,.24*(y-lip.y),0)),(x,y-.048,z),(x,y,z)],.003,"leaf.5c8864",8)
    bulb((x,y-.01,z),(.014,.011,.014),"leaf.5c8864",12,6)
    for p in range(6):
        a=p*pi/3
        bulb((x+.021*cos(a),y,z+.021*sin(a)),(.021,.014,.021),ivory if j%2 else rose,10,6)
    bulb((x,y+.01,z),(.017,.014,.017),gold,12,6)

# Swept ash and walnut. Each section gives its centre and two half-axes.
# Carry the grain along the bend rather than projecting it onto the room.
def chair_rail(sections,mat,n=16,rounded_tips=False):
    end0,end1=sections[0][0],sections[-1][0]
    if rounded_tips:
        # Carve the end cap *inside* the original station, retaining chair
        # envelope, player grip and the original broad crest silhouette.
        def cap(a,b):
            p,u,v=a
            q,x,y=b
            length=(q-p).length
            scale=min(.009/length,.83)
            return [(p.lerp(q,t*scale),u.lerp(x,t*scale)*sqrt(2*t-t*t),
                     v.lerp(y,t*scale)*sqrt(2*t-t*t))
                    for t in (.10,.24,.46,.70,1.)]
        sections=cap(sections[0],sections[1])+sections[1:-1]+list(reversed(cap(sections[-1],sections[-2])))
    pts,faces,uv=[],[],[]
    length=0.
    for i,(p,u,v) in enumerate(sections):
        if i: length+=(p-sections[i-1][0]).length
        for j in range(n):
            a=tau*j/n
            across=signed_pow(cos(a),.78)
            pts.append(p+u*across+v*signed_pow(sin(a),.78))
            uv.append((length*.86+sections[0][0].x,.5+.073*across))
            if not i: continue
            k=(i-1)*n
            a,b=k+j,k+(j+1)%n
            faces.append((a,b,b+n,a+n))
    if rounded_tips:
        # Index the two smooth poles to the ring mesh. No detached flat caps
        # with a different grain projection and no overlapping triangle fan.
        start,finish=len(pts),len(pts)+1
        pts.extend((end0,end1))
        uv.extend(((end0.x,.5),(end0.x+length*.86,.5)))
        last=start-n
        for j in range(n):
            k=(j+1)%n
            faces.append((start,k,j))
            faces.append((finish,last+j,last+k))
        geometry(pts,faces,mat,uv,smooth=True)
    else:
        geometry(pts,faces,mat,uv,smooth=True)
        geometry(pts[:n],[tuple(reversed(range(n)))],mat)
        geometry(pts[-n:],[tuple(range(n))],mat)

def chair_welt(path,radius,material,cloth_normal):
    """A closed cord with a single continuous ring at the join."""
    n=8
    path=list(path[:-1])
    count=len(path)
    positions,faces,uv=[],[],[]
    for i,p in enumerate(path):
        prev=(p-path[(i-1)%count]).normalized()
        following=(path[(i+1)%count]-p).normalized()
        axis=(prev+following).normalized()
        side=axis.cross(cloth_normal).normalized()
        normal=side.cross(axis).normalized()
        for j in range(n):
            angle=tau*j/n
            positions.append(p+radius*(normal*cos(angle)+side*sin(angle)))
            uv.append((i/count,j/n))
            k=(j+1)%n
            next_i=(i+1)%count
            faces.append((i*n+j,i*n+k,next_i*n+k,next_i*n+j))
    geometry(positions,faces,material,uv,True)
    # Wrap the longitudinal texture coordinates at the topological seam.
    coords=groups[group][3]
    first=len(coords)-4*count*n
    for i in range(count):
        radial=first+4*(i*n+n-1)
        for k in (1,2):
            coords[radial+k]=(coords[radial+k][0],0.)
    for j in range(n):
        a=first+4*((count-1)*n+j)
        coords[a+2]=(1.,coords[a+2][1])
        coords[a+3]=(1.,coords[a+3][1])


def dining_chair(index,s):
    part("DiningChair"+str(index))
    # Rotate the opposite chair by pi, preserving face winding. Local +Z is back.
    def at(x,y,z):
        return V((dx+s*x,y,dz+s*(.884+z)))
    def upright(side,rows,mat):
        chair_rail([(at(side*x,y,z),V((s*w,0,0)),V((0,0,-s*d))) for x,y,z,w,d in rows],mat)
    for side in (-1,1):
        for rear in (-1,1):
            foot=at(.208*side,0,.209*rear)
            tube([foot,foot+V((0,.006,0))],[.014,.015],"solid.463832",16)
            lathe(foot,[(.004,.015),(.006,.0165),(.019,.017),(.021,.016)],gold,16)
            rows=[(.208,.014,.209*rear,.015,.015),(.207,.037,.207*rear,.016,.016),
                  (.199,.212,.184*rear,.019,.020),(.192,.345,.168*rear,.024,.024),
                  (.191,.392,.163*rear,.025,.025)]
            if rear>0:
                # The rear posts flare outside the pad and meet the bow underneath.
                rows.extend([(.205,.456,.164,.022,.023),(.224,.551,.147,.020,.022),
                             (.241,.665,.103,.017,.021),(.246,.735,.071,.016,.020)])
            upright(side,rows,walnut)
        box(at(.19*side,.368,0),(.032,.054,.33),walnut,.009)
        box(at(0,.368,.165*side),(.382,.054,.032),walnut,.009)
        # Paired leaves form an open wishbone from the rear apron to the crest.
        upright(side,[(.015,.376,.17,.015,.013),(.015,.415,.201,.015,.015),
                       (.016,.46,.215,.014,.014),(.018,.541,.204,.014,.012),
                       (.029,.613,.194,.015,.012),(.053,.676,.193,.018,.012),
                       (.089,.744,.204,.02,.013),(.117,.795,.216,.021,.014)],ash)

    bow=[]
    for i in range(-24,25):
        a=i*1.41/24
        c,h=cos(a),sin(a)
        centre=at(.25*h,.726+.109*c*c,.012+.231*c)
        cap=(.54,.9,1.)[min(24-abs(i),2)]
        bow.append((centre,V((0,.026+.036*c*c,s*.006*c))*cap,
                    V((s*.022*h,0,s*.022*c))*cap))
    chair_rail(bow,ash,24,rounded_tips=True)
    for side in (-1,1):
        # Flush dowel heads on the outside of the bent backrest.
        p=at(side*.117,.803,.012+.231*.884)
        normal=V((s*side*.468,-.085,s*.884)).normalized()
        tube([p+normal*.013,p+normal*.022],.008,walnut,16)

    # The upholstered pan narrows around the uprights. A scooped centre
    # and rolled front edge leave the backs of the knees clear.
    def pan(u,v,pad):
        a,b=tau*u,pi*(v-.5)*.996
        r=cos(b)**(.54 if pad else .38)
        z=signed_pow(sin(a),.60)*r
        x=signed_pow(cos(a),.60)*r*(1.-.065*z)
        if not pad:
            return at(.236*x,.399+.016*signed_pow(sin(b),.47),.215*z-.017)
        h=signed_pow(sin(b),.66)
        dip=.012*exp(-3.6*(x*x+(z-.12)**2))
        y=.445+.039*h+max(h,0.)*(.006*x*x-dip-.017*max(0.,-z)**5)
        return at(.233*x,y,.212*z-.017)
    upholstery(56,12,lambda u,v:pan(u,v,False),ash)
    upholstery(64,24,lambda u,v:pan(u,v,True),"suede.779e90")
    # Continuous closed upholstery binding. Same seam height/diameter
    # and matching pan surface, but no doubled cap or spiking join.
    sewn=[V(pan(i/128,.638,True)) for i in range(129)]
    sewn[-1]=sewn[0]
    chair_welt(sewn,.0026,"fabric.e5cb97",V((0.,1.,0.)))

for index,side in enumerate((-1,1)):
    dining_chair(index,side)
